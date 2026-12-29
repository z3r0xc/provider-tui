#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qurl.h");
        type QUrl = cxx_qt_lib::QUrl;
        include!("cxx-qt-lib/qvariant.h");
        type QVariant = cxx_qt_lib::QVariant;
        include!("cxx-qt-lib/qlist.h");
        type QList_QVariant = cxx_qt_lib::QList<QVariant>;
        include!("cxx-qt-lib/qmap.h");
        type QMap_QString_QVariant = cxx_qt_lib::QMap<cxx_qt_lib::QMapPair_QString_QVariant>;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QList_QVariant, providers, cxx_name = "providers")]
        #[qproperty(QList_QVariant, results, cxx_name = "results")]
        #[qproperty(QList_QVariant, summary, cxx_name = "summary")]
        #[qproperty(QList_QVariant, history, cxx_name = "history")]
        #[qproperty(QMap_QString_QVariant, settings, cxx_name = "settings")]
        #[qproperty(bool, running, cxx_name = "running")]
        #[qproperty(bool, finished, cxx_name = "finished")]
        #[qproperty(i32, total_count, cxx_name = "totalCount")]
        #[qproperty(i32, done_count, cxx_name = "doneCount")]
        #[qproperty(i32, error_count, cxx_name = "errorCount")]
        #[qproperty(i32, pending_count, cxx_name = "pendingCount")]
        #[qproperty(f64, elapsed_ms, cxx_name = "elapsedMs")]
        #[qproperty(QString, status_message, cxx_name = "statusMessage")]
        #[qproperty(QString, error_message, cxx_name = "errorMessage")]
        #[qproperty(QString, keyring_mode, cxx_name = "keyringMode")]
        #[qproperty(QString, db_path, cxx_name = "dbPath")]
        #[qproperty(QString, key_location, cxx_name = "keyLocation")]
        type Backend = super::BackendRust;

        #[qinvokable]
        #[cxx_name = "reload"]
        fn reload(self: Pin<&mut Self>) -> bool;

        #[qinvokable]
        #[cxx_name = "addProvider"]
        fn add_provider(
            self: Pin<&mut Self>,
            name: &QString,
            base_url: &QString,
            api_key: &QString,
        ) -> bool;

        #[qinvokable]
        #[cxx_name = "updateProvider"]
        fn update_provider(
            self: Pin<&mut Self>,
            index: i32,
            name: &QString,
            base_url: &QString,
            api_key: &QString,
        ) -> bool;

        #[qinvokable]
        #[cxx_name = "deleteProvider"]
        fn delete_provider(self: Pin<&mut Self>, index: i32) -> bool;

        #[qinvokable]
        #[cxx_name = "toggleProvider"]
        fn toggle_provider(self: Pin<&mut Self>, index: i32, selected: bool) -> bool;

        #[qinvokable]
        #[cxx_name = "selectAllProviders"]
        fn select_all_providers(self: Pin<&mut Self>, selected: bool) -> bool;

        #[qinvokable]
        #[cxx_name = "saveSettings"]
        fn save_settings(
            self: Pin<&mut Self>,
            filters: &QString,
            prompt: &QString,
            max_tokens: i32,
            concurrency: i32,
            timeout_secs: f64,
        ) -> bool;

        #[qinvokable]
        #[cxx_name = "startRun"]
        fn start_run(self: Pin<&mut Self>) -> bool;

        #[qinvokable]
        #[cxx_name = "cancelRun"]
        fn cancel_run(self: Pin<&mut Self>) -> bool;

        #[qinvokable]
        #[cxx_name = "refreshHistory"]
        fn refresh_history(self: Pin<&mut Self>) -> bool;

        #[qinvokable]
        #[cxx_name = "deleteHistory"]
        fn delete_history(self: Pin<&mut Self>, id: &QString) -> bool;

        #[qinvokable]
        #[cxx_name = "exportHistoryJson"]
        fn export_history_json(self: Pin<&mut Self>, id: &QString, file_url: &QUrl) -> bool;

        #[qinvokable]
        #[cxx_name = "exportHistoryCsv"]
        fn export_history_csv(self: Pin<&mut Self>, id: &QString, file_url: &QUrl) -> bool;

        #[qinvokable]
        #[cxx_name = "promoteKeysToKeyring"]
        fn promote_keys_to_keyring(self: Pin<&mut Self>) -> bool;
    }

    impl cxx_qt::Threading for Backend {}
}

use crate::convert;
use core::pin::Pin;
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use cxx_qt_lib::QUrl;
use cxx_qt_lib::QVariant;
use cxx_qt_lib::{QList, QMap, QMapPair_QString_QVariant};
use provider_core::{
    config::{ConfigError, Provider},
    history::{HistoryRecord, export_csv, export_json, now_ms},
    run::{ApiEvent, RunOptions, RunState, RunStatus},
    settings::SavedOptions,
    storage::{EncryptedDb, KeyMode, default_db_path, keyfile_path},
};
use serde_json::Value;
use std::{
    path::PathBuf,
    sync::{
        Arc, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

/// Set once in `main` before the QML engine loads; holds the tokio runtime handle.
pub static RUNTIME_HANDLE: OnceLock<tokio::runtime::Handle> = OnceLock::new();

type VariantList = QList<QVariant>;
type VariantMap = QMap<QMapPair_QString_QVariant>;

/// Icon stem (see `assets/icons/`) matching a provider base URL's host (and port).
pub fn brand_for_url(base_url: &str) -> &'static str {
    let rest = base_url
        .trim()
        .split_once("://")
        .map_or(base_url, |(_, rest)| rest);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let authority = authority.rsplit_once('@').map_or(authority, |(_, host)| host);
    let (host, port) = match authority.rsplit_once(':') {
        Some((host, port)) => (host, port.parse::<u16>().ok()),
        None => (authority, None),
    };
    let host = host.to_ascii_lowercase();

    let matches = |needles: &[&str]| needles.iter().any(|needle| host.contains(needle));
    if matches(&["openai"]) {
        "openai"
    } else if matches(&["anthropic", "claude"]) {
        "anthropic"
    } else if matches(&["generativelanguage", "gemini"]) {
        "googlegemini"
    } else if matches(&["google"]) {
        "google"
    } else if matches(&["openrouter"]) {
        "openrouter"
    } else if matches(&["mistral"]) {
        "mistralai"
    } else if matches(&["groq"]) {
        "groq"
    } else if matches(&["ollama"]) || port == Some(11434) {
        "ollama"
    } else if matches(&["huggingface", "hf.co"]) {
        "huggingface"
    } else if matches(&["deepseek"]) {
        "deepseek"
    } else if matches(&["x.ai", "xai"]) {
        "xai"
    } else if matches(&["dashscope", "aliyun", "qwen"]) {
        "qwen"
    } else if matches(&["moonshot", "kimi"]) {
        "kimi"
    } else if matches(&["bigmodel", "zhipu", "glm"]) {
        "zhipu"
    } else if matches(&["meta"]) {
        "meta"
    } else {
        "server"
    }
}

/// Icon stem (see `assets/icons/`) for the company that releases the model, if recognisable.
pub fn brand_for_model(model: &str) -> &'static str {
    let lowered = model.trim().to_ascii_lowercase();
    let tokens: Vec<&str> = lowered
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|token| !token.is_empty())
        .collect();
    if tokens.is_empty() {
        return "server";
    }
    let exact = |needles: &[&str]| tokens.iter().any(|token| needles.contains(token));
    let prefix = |needles: &[&str]| {
        tokens
            .iter()
            .any(|token| needles.iter().any(|needle| token.starts_with(needle)))
    };

    if prefix(&["huggingface"]) || exact(&["hf"]) || lowered.starts_with("hf-") {
        "huggingface"
    } else if prefix(&["gpt", "chatgpt", "davinci", "codex", "sora"])
        || prefix(&["o1", "o3", "o4"])
        || lowered.starts_with("text-embedding")
    {
        "openai"
    } else if prefix(&["claude"]) {
        "anthropic"
    } else if prefix(&["gemini"]) {
        "googlegemini"
    } else if prefix(&["gemma", "imagen", "veo", "palm"]) {
        "google"
    } else if prefix(&["deepseek"]) {
        "deepseek"
    } else if prefix(&["glm", "chatglm", "cogview", "cogvideo"]) {
        "zhipu"
    } else if prefix(&["qwen", "qwq", "qvq"]) {
        "qwen"
    } else if prefix(&["kimi", "moonshot"]) {
        "kimi"
    } else if prefix(&["minimax", "abab", "hailuo"]) {
        "minimax"
    } else if prefix(&["mistral", "magistral", "codestral", "pixtral", "devstral", "voxtral"]) {
        "mistralai"
    } else if prefix(&["llama"]) || exact(&["meta"]) {
        "meta"
    } else if prefix(&["grok"]) {
        "xai"
    } else if prefix(&["ernie"]) {
        "baidu"
    } else if prefix(&["hunyuan"]) {
        "tencent"
    } else if prefix(&["doubao"]) || exact(&["seed"]) {
        "bytedance"
    } else if prefix(&["sonar"]) {
        "perplexity"
    } else {
        "server"
    }
}

fn usize_index(index: i32, len: usize) -> Option<usize> {
    usize::try_from(index).ok().filter(|index| *index < len)
}

fn open_db(path: &std::path::Path) -> Result<EncryptedDb, ConfigError> {
    EncryptedDb::open(path)
}

fn json_to_qvariant(value: &Value) -> QVariant {
    match value {
        Value::Null => QVariant::default(),
        Value::Bool(value) => QVariant::from(value),
        Value::Number(number) => {
            if let Some(integer) = number.as_i64() {
                match i32::try_from(integer) {
                    Ok(value) => QVariant::from(&value),
                    Err(_) => QVariant::from(&integer),
                }
            } else {
                QVariant::from(&number.as_f64().unwrap_or(0.0))
            }
        }
        Value::String(text) => QVariant::from(&QString::from(text.as_str())),
        Value::Array(items) => {
            let mut list = VariantList::default();
            for item in items {
                list.append(json_to_qvariant(item));
            }
            QVariant::from(&list)
        }
        Value::Object(entries) => {
            let mut map = VariantMap::default();
            for (key, item) in entries {
                map.insert_clone(&QString::from(key.as_str()), &json_to_qvariant(item));
            }
            QVariant::from(&map)
        }
    }
}

fn to_variant_list(value: &Value) -> VariantList {
    let mut list = VariantList::default();
    if let Value::Array(items) = value {
        for item in items {
            list.append(json_to_qvariant(item));
        }
    }
    list
}

fn to_variant_map(value: &Value) -> VariantMap {
    let mut map = VariantMap::default();
    if let Value::Object(entries) = value {
        for (key, item) in entries {
            map.insert_clone(&QString::from(key.as_str()), &json_to_qvariant(item));
        }
    }
    map
}

pub struct BackendRust {
    providers: VariantList,
    results: VariantList,
    summary: VariantList,
    history: VariantList,
    settings: VariantMap,
    running: bool,
    finished: bool,
    total_count: i32,
    done_count: i32,
    error_count: i32,
    pending_count: i32,
    elapsed_ms: f64,
    status_message: QString,
    error_message: QString,
    keyring_mode: QString,
    db_path: QString,
    key_location: QString,

    run: RunState,
    providers_data: Vec<Provider>,
    selected: Vec<bool>,
    options: SavedOptions,
    history_records: Vec<HistoryRecord>,
    db_path_buf: PathBuf,
    run_started_ms: u64,
    run_options: Option<RunOptions>,
    run_active: Arc<AtomicBool>,
}

impl Default for BackendRust {
    fn default() -> Self {
        let db_path_buf = default_db_path();
        let options = SavedOptions::default();
        let settings = to_variant_map(&convert::settings_value(&options));
        Self {
            providers: VariantList::default(),
            results: VariantList::default(),
            summary: VariantList::default(),
            history: VariantList::default(),
            settings,
            running: false,
            finished: false,
            total_count: 0,
            done_count: 0,
            error_count: 0,
            pending_count: 0,
            elapsed_ms: 0.0,
            status_message: QString::from("Готово"),
            error_message: QString::from(""),
            keyring_mode: QString::from("unavailable"),
            db_path: QString::from(db_path_buf.to_string_lossy().as_ref()),
            key_location: QString::from(""),
            run: RunState::new(),
            providers_data: Vec::new(),
            selected: Vec::new(),
            options,
            history_records: Vec::new(),
            db_path_buf,
            run_started_ms: 0,
            run_options: None,
            run_active: Arc::new(AtomicBool::new(false)),
        }
    }
}

impl qobject::Backend {
    fn succeed(mut self: Pin<&mut Self>, message: impl Into<String>) -> bool {
        self.as_mut().set_error_message(QString::from(""));
        self.as_mut().set_status_message(QString::from(message.into()));
        true
    }

    fn fail(mut self: Pin<&mut Self>, message: impl Into<String>) -> bool {
        self.as_mut().set_error_message(QString::from(message.into()));
        false
    }

    fn set_providers_view(mut self: Pin<&mut Self>) {
        let value = {
            let this = self.as_ref();
            let rust = this.rust();
            convert::providers_list(&rust.providers_data, &rust.selected)
        };
        let list = to_variant_list(&value);
        self.as_mut().set_providers(list);
    }

    fn sync_run_view(mut self: Pin<&mut Self>) {
        let (results, summary, total, done, errors, pending) = {
            let this = self.as_ref();
            let rust = this.rust();
            let (results, summary) = convert::run_views(&rust.run.results);
            let done = rust
                .run
                .results
                .iter()
                .filter(|entry| entry.status == RunStatus::Done)
                .count();
            let errors = rust
                .run
                .results
                .iter()
                .filter(|entry| entry.status == RunStatus::Error)
                .count();
            (
                results,
                summary,
                rust.run.results.len(),
                done,
                errors,
                rust.run.pending(),
            )
        };
        self.as_mut().set_results(to_variant_list(&results));
        self.as_mut().set_summary(to_variant_list(&summary));
        self.as_mut().set_total_count(total as i32);
        self.as_mut().set_done_count(done as i32);
        self.as_mut().set_error_count(errors as i32);
        self.as_mut().set_pending_count(pending as i32);
    }

    fn apply_run_event(mut self: Pin<&mut Self>, event: ApiEvent) {
        let finished = {
            let mut rust = self.as_mut().rust_mut();
            if !rust.running {
                return;
            }
            rust.run.apply(event);
            rust.run.is_finished()
        };
        if finished {
            self.as_mut().finish_run();
        } else {
            self.as_mut().sync_run_view();
        }
    }

    fn refresh_storage_status(mut self: Pin<&mut Self>, db: &EncryptedDb) {
        let mode = db.key_mode();
        let location = {
            let this = self.as_ref();
            let rust = this.rust();
            if mode == KeyMode::Keyfile {
                keyfile_path(&rust.db_path_buf)
                    .to_string_lossy()
                    .into_owned()
            } else {
                String::new()
            }
        };
        self.as_mut().set_keyring_mode(QString::from(mode.as_str()));
        self.as_mut().set_key_location(QString::from(location.as_str()));
    }

    fn finish_run(mut self: Pin<&mut Self>) {
        let status_message = {
            let mut rust = self.as_mut().rust_mut();
            rust.run_active.store(false, Ordering::Relaxed);
            let duration_ms = rust
                .run
                .elapsed()
                .map(|duration| duration.as_millis() as u64)
                .unwrap_or(0);
            let total = rust.run.results.len();
            let errors = rust
                .run
                .results
                .iter()
                .filter(|entry| entry.status == RunStatus::Error)
                .count();
            let mut history_error = None;
            if let Some(options) = rust.run_options.as_ref() {
                let record = HistoryRecord::from_run(
                    now_ms().to_string(),
                    rust.run_started_ms,
                    duration_ms,
                    options,
                    &rust.run.results,
                );
                let saved = open_db(&rust.db_path_buf)
                    .and_then(|db| db.append_history(&record));
                if let Err(error) = saved {
                    history_error = Some(error.to_string());
                }
                rust.history_records.push(record);
                convert::sort_history_desc(&mut rust.history_records);
            }
            match history_error {
                Some(error) => format!(
                    "Проверка завершена: {total} моделей, ошибок {errors}; история не сохранена: {error}"
                ),
                None => format!("Проверка завершена: {total} моделей, ошибок {errors}"),
            }
        };

        self.as_mut().sync_run_view();

        let history_value = {
            let this = self.as_ref();
            let rust = this.rust();
            convert::history_list(&rust.history_records)
        };
        self.as_mut().set_history(to_variant_list(&history_value));
        self.as_mut().set_running(false);
        self.as_mut().set_finished(true);
        self.as_mut().set_elapsed_ms(0.0);
        self.as_mut().set_pending_count(0);
        self.as_mut().set_status_message(QString::from(status_message.as_str()));
    }

    pub fn reload(mut self: Pin<&mut Self>) -> bool {
        let db = match open_db(self.as_ref().rust().db_path_buf.as_path()) {
            Ok(db) => db,
            Err(error) => return self.as_mut().fail(error.to_string()),
        };
        let providers = match db.load_providers() {
            Ok(providers) => providers,
            Err(error) => return self.as_mut().fail(error.to_string()),
        };
        let settings = match db.load_settings() {
            Ok(Some(settings)) => settings,
            Ok(None) => SavedOptions::default(),
            Err(error) => return self.as_mut().fail(error.to_string()),
        };
        let mut history = match db.load_history() {
            Ok(history) => history,
            Err(error) => return self.as_mut().fail(error.to_string()),
        };
        convert::sort_history_desc(&mut history);

        let history_value = convert::history_list(&history);
        let settings_value = convert::settings_value(&settings);

        {
            let mut rust = self.as_mut().rust_mut();
            rust.selected = vec![true; providers.len()];
            rust.providers_data = providers;
            rust.options = settings;
            rust.history_records = history;
        }

        self.as_mut().set_settings(to_variant_map(&settings_value));
        self.as_mut().set_history(to_variant_list(&history_value));
        self.as_mut().set_providers_view();
        self.as_mut().refresh_storage_status(&db);
        self.as_mut().set_error_message(QString::from(""));
        true
    }

    pub fn add_provider(
        mut self: Pin<&mut Self>,
        name: &QString,
        base_url: &QString,
        api_key: &QString,
    ) -> bool {
        let provider = Provider {
            name: name.to_string().trim().to_owned(),
            base_url: base_url.to_string().trim().to_owned(),
            api_key: api_key.to_string().trim().to_owned(),
        };
        if let Err(error) = provider.validate() {
            return self.as_mut().fail(error.to_string());
        }
        let duplicate = self
            .as_ref()
            .rust()
            .providers_data
            .iter()
            .any(|item| item.name == provider.name);
        if duplicate {
            return self
                .as_mut()
                .fail(format!("провайдер с именем «{}» уже существует", provider.name));
        }
        let mut next = self.as_ref().rust().providers_data.clone();
        next.push(provider.clone());
        let saved = open_db(self.as_ref().rust().db_path_buf.as_path())
            .and_then(|db| {
                db.save_providers(&next)?;
                Ok(db)
            });
        match saved {
            Ok(db) => {
                {
                    let mut rust = self.as_mut().rust_mut();
                    rust.providers_data.push(provider);
                    rust.selected.push(true);
                }
                self.as_mut().set_providers_view();
                self.as_mut().refresh_storage_status(&db);
                self.as_mut().succeed("Провайдер добавлен")
            }
            Err(error) => self.as_mut().fail(error.to_string()),
        }
    }

    pub fn update_provider(
        mut self: Pin<&mut Self>,
        index: i32,
        name: &QString,
        base_url: &QString,
        api_key: &QString,
    ) -> bool {
        let Some(index) = usize_index(index, self.as_ref().rust().providers_data.len()) else {
            return self.as_mut().fail("провайдер не найден");
        };
        let existing_key = self.as_ref().rust().providers_data[index].api_key.clone();
        let new_key = api_key.to_string().trim().to_owned();
        let provider = Provider {
            name: name.to_string().trim().to_owned(),
            base_url: base_url.to_string().trim().to_owned(),
            api_key: if new_key.is_empty() {
                existing_key
            } else {
                new_key
            },
        };
        if let Err(error) = provider.validate() {
            return self.as_mut().fail(error.to_string());
        }
        let duplicate = self
            .as_ref()
            .rust()
            .providers_data
            .iter()
            .enumerate()
            .any(|(other, item)| other != index && item.name == provider.name);
        if duplicate {
            return self
                .as_mut()
                .fail(format!("провайдер с именем «{}» уже существует", provider.name));
        }
        let mut next = self.as_ref().rust().providers_data.clone();
        next[index] = provider.clone();
        let saved = open_db(self.as_ref().rust().db_path_buf.as_path())
            .and_then(|db| {
                db.save_providers(&next)?;
                Ok(db)
            });
        match saved {
            Ok(db) => {
                self.as_mut().rust_mut().providers_data[index] = provider;
                self.as_mut().set_providers_view();
                self.as_mut().refresh_storage_status(&db);
                self.as_mut().succeed("Провайдер обновлён")
            }
            Err(error) => self.as_mut().fail(error.to_string()),
        }
    }

    pub fn delete_provider(mut self: Pin<&mut Self>, index: i32) -> bool {
        let Some(index) = usize_index(index, self.as_ref().rust().providers_data.len()) else {
            return self.as_mut().fail("провайдер не найден");
        };
        let next: Vec<Provider> = {
            let this = self.as_ref();
            let rust = this.rust();
            rust.providers_data
                .iter()
                .enumerate()
                .filter(|(other, _)| *other != index)
                .map(|(_, provider)| provider.clone())
                .collect()
        };
        let saved = open_db(self.as_ref().rust().db_path_buf.as_path())
            .and_then(|db| {
                db.save_providers(&next)?;
                Ok(db)
            });
        match saved {
            Ok(db) => {
                {
                    let mut rust = self.as_mut().rust_mut();
                    rust.providers_data.remove(index);
                    if index < rust.selected.len() {
                        rust.selected.remove(index);
                    }
                }
                self.as_mut().set_providers_view();
                self.as_mut().refresh_storage_status(&db);
                self.as_mut().succeed("Провайдер удалён")
            }
            Err(error) => self.as_mut().fail(error.to_string()),
        }
    }

    pub fn toggle_provider(mut self: Pin<&mut Self>, index: i32, selected: bool) -> bool {
        let Some(index) = usize_index(index, self.as_ref().rust().selected.len()) else {
            return self.as_mut().fail("провайдер не найден");
        };
        self.as_mut().rust_mut().selected[index] = selected;
        self.as_mut().set_providers_view();
        true
    }

    pub fn select_all_providers(mut self: Pin<&mut Self>, selected: bool) -> bool {
        self.as_mut().rust_mut().selected.fill(selected);
        self.as_mut().set_providers_view();
        true
    }

    pub fn save_settings(
        mut self: Pin<&mut Self>,
        filters: &QString,
        prompt: &QString,
        max_tokens: i32,
        concurrency: i32,
        timeout_secs: f64,
    ) -> bool {
        if max_tokens <= 0 {
            return self.as_mut().fail("max_tokens должен быть больше нуля");
        }
        if concurrency <= 0 {
            return self.as_mut().fail("concurrency должна быть больше нуля");
        }
        let saved = SavedOptions {
            filters: convert::parse_filters(&filters.to_string()),
            prompt: prompt.to_string(),
            max_tokens: max_tokens as u32,
            concurrency: concurrency as usize,
            timeout_secs,
        };
        if let Err(error) = saved.to_options() {
            return self.as_mut().fail(error.to_string());
        }
        let result = open_db(self.as_ref().rust().db_path_buf.as_path())
            .and_then(|db| db.save_settings(&saved));
        match result {
            Ok(()) => {
                self.as_mut().rust_mut().options = saved.clone();
                let value = convert::settings_value(&saved);
                self.as_mut().set_settings(to_variant_map(&value));
                self.as_mut().succeed("Настройки сохранены")
            }
            Err(error) => self.as_mut().fail(error.to_string()),
        }
    }

    pub fn start_run(mut self: Pin<&mut Self>) -> bool {
        if self.as_ref().rust().running {
            return self.as_mut().fail("проверка уже выполняется");
        }
        let Some(handle) = RUNTIME_HANDLE.get().cloned() else {
            return self.as_mut().fail("среда выполнения Tokio не запущена");
        };
        let options = match self.as_ref().rust().options.to_options() {
            Ok(options) => options,
            Err(error) => return self.as_mut().fail(error.to_string()),
        };
        let selected_providers: Vec<Provider> = {
            let this = self.as_ref();
            let rust = this.rust();
            rust.providers_data
                .iter()
                .zip(&rust.selected)
                .filter(|(_, selected)| **selected)
                .map(|(provider, _)| provider.clone())
                .collect()
        };
        if selected_providers.is_empty() {
            return self.as_mut().fail("не выбран ни один провайдер");
        }

        let rx = {
            let mut rust = self.as_mut().rust_mut();
            let rx = rust.run.start(&handle, &selected_providers, options.clone());
            rust.run_options = Some(options);
            rust.run_started_ms = now_ms();
            let active = Arc::new(AtomicBool::new(true));
            let previous = std::mem::replace(&mut rust.run_active, active);
            previous.store(false, Ordering::Relaxed);
            rx
        };
        let Some(mut rx) = rx else {
            return self.as_mut().fail("не удалось запустить проверку");
        };
        let active = self.as_ref().rust().run_active.clone();

        self.as_mut().set_results(VariantList::default());
        self.as_mut().set_summary(VariantList::default());
        self.as_mut().set_total_count(0);
        self.as_mut().set_done_count(0);
        self.as_mut().set_error_count(0);
        self.as_mut().set_pending_count(0);
        self.as_mut().set_elapsed_ms(0.0);
        self.as_mut().set_error_message(QString::from(""));
        self.as_mut().set_status_message(QString::from("Проверка выполняется…"));
        self.as_mut().set_running(true);
        self.as_mut().set_finished(false);

        let qt_thread = self.qt_thread();

        let qt_forward = qt_thread.clone();
        handle.spawn(async move {
            while let Some(event) = rx.recv().await {
                let qt = qt_forward.clone();
                let _ = qt.queue(move |mut backend| {
                    backend.as_mut().apply_run_event(event);
                });
            }
        });

        let qt_tick = qt_thread;
        let active_tick = active;
        handle.spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_millis(100)).await;
                if !active_tick.load(Ordering::Relaxed) || qt_tick.is_destroyed() {
                    break;
                }
                let active_closure = active_tick.clone();
                let queued = qt_tick.queue(move |mut backend| {
                    if !active_closure.load(Ordering::Relaxed) {
                        return;
                    }
                    let update = {
                        let this = backend.as_ref();
                        let rust = this.rust();
                        if !rust.running {
                            return;
                        }
                        (
                            rust.run
                                .elapsed()
                                .map(|duration| duration.as_secs_f64() * 1000.0)
                                .unwrap_or(0.0),
                            rust.run.pending() as i32,
                        )
                    };
                    backend.as_mut().set_elapsed_ms(update.0);
                    backend.as_mut().set_pending_count(update.1);
                });
                if queued.is_err() {
                    break;
                }
            }
        });

        true
    }

    pub fn cancel_run(mut self: Pin<&mut Self>) -> bool {
        let was_running = {
            let mut rust = self.as_mut().rust_mut();
            let was_running = rust.running;
            rust.run.cancel();
            rust.run_active.store(false, Ordering::Relaxed);
            was_running
        };
        self.as_mut().sync_run_view();
        self.as_mut().set_pending_count(0);
        self.as_mut().set_elapsed_ms(0.0);
        self.as_mut().set_running(false);
        self.as_mut().set_finished(false);
        if was_running {
            self.as_mut().set_status_message(QString::from("Проверка отменена"));
        }
        true
    }

    pub fn refresh_history(mut self: Pin<&mut Self>) -> bool {
        let result = open_db(self.as_ref().rust().db_path_buf.as_path())
            .and_then(|db| db.load_history());
        match result {
            Ok(mut records) => {
                convert::sort_history_desc(&mut records);
                let value = convert::history_list(&records);
                self.as_mut().rust_mut().history_records = records;
                self.as_mut().set_history(to_variant_list(&value));
                self.as_mut().set_error_message(QString::from(""));
                true
            }
            Err(error) => self.as_mut().fail(error.to_string()),
        }
    }

    pub fn delete_history(mut self: Pin<&mut Self>, id: &QString) -> bool {
        let id_string = id.to_string();
        let result = open_db(self.as_ref().rust().db_path_buf.as_path())
            .and_then(|db| db.remove_history(&id_string));
        match result {
            Ok(true) => {
                let value = {
                    let mut rust = self.as_mut().rust_mut();
                    rust.history_records.retain(|record| record.id != id_string);
                    convert::history_list(&rust.history_records)
                };
                self.as_mut().set_history(to_variant_list(&value));
                self.as_mut().succeed("Запись истории удалена")
            }
            Ok(false) => self.as_mut().fail("запись истории не найдена"),
            Err(error) => self.as_mut().fail(error.to_string()),
        }
    }

    pub fn export_history_json(self: Pin<&mut Self>, id: &QString, file_url: &QUrl) -> bool {
        self.export_history(id, file_url, false)
    }

    pub fn export_history_csv(self: Pin<&mut Self>, id: &QString, file_url: &QUrl) -> bool {
        self.export_history(id, file_url, true)
    }

    fn export_history(
        mut self: Pin<&mut Self>,
        id: &QString,
        file_url: &QUrl,
        csv: bool,
    ) -> bool {
        let id_string = id.to_string();
        let path = file_url.to_local_file_or_default().to_string();
        if path.is_empty() {
            return self.as_mut().fail("некорректный путь экспорта");
        }
        let record = self
            .as_ref()
            .rust()
            .history_records
            .iter()
            .find(|record| record.id == id_string)
            .cloned();
        let Some(record) = record else {
            return self.as_mut().fail("запись истории не найдена");
        };
        let path_buf = PathBuf::from(&path);
        let result = if csv {
            export_csv(&path_buf, &record)
        } else {
            export_json(&path_buf, &record)
        };
        match result {
            Ok(()) => self.as_mut().succeed(format!("Экспортировано: {path}")),
            Err(error) => self.as_mut().fail(error.to_string()),
        }
    }

    pub fn promote_keys_to_keyring(mut self: Pin<&mut Self>) -> bool {
        let db = match open_db(self.as_ref().rust().db_path_buf.as_path()) {
            Ok(db) => db,
            Err(error) => return self.as_mut().fail(error.to_string()),
        };
        match db.promote_key_to_keyring() {
            Ok(switched) => {
                self.as_mut().refresh_storage_status(&db);
                let message = if switched {
                    "Ключ перенесён в хранилище ОС"
                } else {
                    "Ключ уже находится в хранилище ОС"
                };
                self.as_mut().succeed(message)
            }
            Err(error) => self.as_mut().fail(error.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{brand_for_model, brand_for_url};

    #[test]
    fn brand_matches_known_hosts() {
        assert_eq!(brand_for_url("https://api.openai.com/v1"), "openai");
        assert_eq!(
            brand_for_url("https://api.anthropic.com/v1"),
            "anthropic"
        );
        assert_eq!(brand_for_url("https://claude.example.com/v1"), "anthropic");
        assert_eq!(
            brand_for_url("https://generativelanguage.googleapis.com/v1beta"),
            "googlegemini"
        );
        assert_eq!(
            brand_for_url("https://gemini-proxy.local/v1"),
            "googlegemini"
        );
        assert_eq!(brand_for_url("https://ai.google.dev/v1"), "google");
        assert_eq!(brand_for_url("https://openrouter.ai/api/v1"), "openrouter");
        assert_eq!(
            brand_for_url("https://api.mistral.ai/v1"),
            "mistralai"
        );
        assert_eq!(brand_for_url("https://api.groq.com/openai/v1"), "groq");
        assert_eq!(brand_for_url("https://api.deepseek.com/v1"), "deepseek");
        assert_eq!(brand_for_url("https://api.x.ai/v1"), "xai");
        assert_eq!(brand_for_url("https://api.cloudflare.com/client/v4"), "server");
    }

    #[test]
    fn brand_matches_ollama_by_host_or_port() {
        assert_eq!(brand_for_url("http://localhost:11434/v1"), "ollama");
        assert_eq!(brand_for_url("http://127.0.0.1:11434"), "ollama");
        assert_eq!(brand_for_url("https://ollama.example.com/v1"), "ollama");
        assert_eq!(brand_for_url("http://localhost:8080/v1"), "server");
    }

    #[test]
    fn brand_matches_remaining_vendors() {
        assert_eq!(
            brand_for_url("https://api-inference.huggingface.co/models"),
            "huggingface"
        );
        assert_eq!(brand_for_url("https://router.hf.co/v1"), "huggingface");
        assert_eq!(
            brand_for_url("https://dashscope.aliyuncs.com/compatible-mode/v1"),
            "qwen"
        );
        assert_eq!(
            brand_for_url("https://api.moonshot.cn/v1"),
            "kimi"
        );
        assert_eq!(
            brand_for_url("https://open.bigmodel.cn/api/paas/v4"),
            "zhipu"
        );
        assert_eq!(brand_for_url("https://api.meta.ai/v1"), "meta");
    }

    #[test]
    fn brand_is_case_insensitive_and_ignores_path_userinfo() {
        assert_eq!(brand_for_url("HTTPS://API.OPENAI.COM/v1"), "openai");
        assert_eq!(brand_for_url("user:pass@api.openai.com:443/v1"), "openai");
        assert_eq!(
            brand_for_url("https://example.com/openai/v1"),
            "server"
        );
        assert_eq!(brand_for_url(""), "server");
    }

    #[test]
    fn brand_for_model_matches_release_companies() {
        assert_eq!(brand_for_model("gpt-4.1"), "openai");
        assert_eq!(brand_for_model("GPT-5 mini"), "openai");
        assert_eq!(brand_for_model("o1-preview"), "openai");
        assert_eq!(brand_for_model("text-embedding-3-small"), "openai");
        assert_eq!(brand_for_model("claude-sonnet-4-5"), "anthropic");
        assert_eq!(brand_for_model("gemini-2.5-pro"), "googlegemini");
        assert_eq!(brand_for_model("gemma-3-27b"), "google");
        assert_eq!(brand_for_model("deepseek-v4"), "deepseek");
        assert_eq!(brand_for_model("glm-5.3"), "zhipu");
        assert_eq!(brand_for_model("qwen3-max"), "qwen");
        assert_eq!(brand_for_model("moonshot-v1-8k"), "kimi");
        assert_eq!(brand_for_model("minimax-m2"), "minimax");
        assert_eq!(brand_for_model("mistral-large-latest"), "mistralai");
        assert_eq!(brand_for_model("meta-llama/Llama-3.1-70B"), "meta");
        assert_eq!(brand_for_model("grok-4"), "xai");
        assert_eq!(brand_for_model("ernie-4.5"), "baidu");
        assert_eq!(brand_for_model("hunyuan-turbos"), "tencent");
        assert_eq!(brand_for_model("doubao-seed-1.6"), "bytedance");
        assert_eq!(brand_for_model("sonar-pro"), "perplexity");
        assert_eq!(brand_for_model("hf-meta-llama/Llama-3"), "huggingface");
    }

    #[test]
    fn brand_for_model_avoids_substring_false_positives() {
        assert_eq!(brand_for_model("foo-o1-bar"), "openai");
        assert_eq!(brand_for_model("logo1"), "server");
        assert_eq!(brand_for_model("microphone"), "server");
        assert_eq!(brand_for_model("seedream-3"), "server");
        assert_eq!(brand_for_model("custom-model"), "server");
        assert_eq!(brand_for_model(""), "server");
    }
}
