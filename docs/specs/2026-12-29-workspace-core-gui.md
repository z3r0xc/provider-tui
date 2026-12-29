# Workspace core + TUI + GUI (QML/CXX-Qt)

Дата: 2026-12-29
Статус: контракт для реализации (SDD)

## Цель

1. Вынести бизнес-логику в `crates/provider-core` (без UI-зависимостей), оставить TUI тонким слоем, добавить GUI на QML + CXX-Qt 0.10.
2. Закрыть замечания к текущему приложению: русифицировать пользовательские строки, сохраняемые настройки запуска, хранение ключей в OS keyring + миграция, история запусков + экспорт JSON/CSV, графики, `.codegraph/` в `.gitignore`.

## Архитектура

```
provider-tui/
├── Cargo.toml                     workspace: crates/provider-core, crates/provider-tui, crates/provider-gui
├── crates/provider-core/          api, config, run, summary, settings, history, secrets
├── crates/provider-tui/           ratatui/crossterm UI поверх provider-core
└── crates/provider-gui/           QML + CXX-Qt 0.10 (бинарник provider-gui)
```

Зависимости: `provider-tui` и `provider-gui` зависят только от `provider-core`. `provider-core` не зависит от ratatui/crossterm/Qt.

## Контракт provider-core

### config.rs (готово)
`Provider { name, base_url, api_key }`, `Provider::masked_key`, `Provider::validate`, `Provider::endpoint`.
`ConfigError { Io, Json, Invalid(String) }` — сообщения на русском.
`provider_name(&str) -> String`, `expand_home(PathBuf) -> PathBuf`.
`read_providers(&Path) -> Result<Vec<Provider>, ConfigError>` (пустой файл/нет файла → `Vec::new()`, без валидации).
`load_store` = `read_providers` + `validate` каждого.
`write_providers` = запись pretty JSON атомарно (tmp + rename, на unix 0600), без валидации.
`save_store` = `validate` + `write_providers`.

### api.rs (готово, строки ошибок на русском)
Без изменений API: `fetch_models`, `test_model`, `build_client`, `CheckOptions`, `ModelProgress`, `ModelMetrics`, `ApiError`.

### run.rs (новый; извлечь из crates/provider-tui/src/app.rs без изменения логики)
```rust
#[derive(Clone, Debug)]
pub struct RunOptions { pub filters: Vec<String>, pub prompt: String, pub max_tokens: u32, pub concurrency: usize, pub timeout: Duration }
impl Default // prompt = "Напиши один короткий абзац о будущем искусственного интеллекта.", max_tokens = 128, concurrency = 3, timeout = 120s

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunStatus { Waiting, Running, Done, Error }

#[derive(Clone, Debug)]
pub struct ResultEntry { provider, model, status, metrics, error: Option<ApiError>, started_at: Option<Instant>, last_chunk_at: Option<Instant> }
impl ResultEntry { pub fn new(provider: String, model: String) -> Self; pub fn is_terminal(&self) -> bool }

#[derive(Debug)]
pub enum ApiEvent { ModelsLoaded{generation,provider,result}, ModelStarted{generation,provider,model}, ModelChunk{generation,provider,model,chunks,ttft}, ModelFinished{generation,provider,model,result} }
impl ApiEvent { pub fn generation(&self) -> u64 }

#[derive(Default)]
pub struct RunState { pub results: Vec<ResultEntry>, pub started_at: Option<Instant>, /* private */ }
impl RunState {
    pub fn new() -> Self;
    pub fn start(&mut self, handle: &tokio::runtime::Handle, providers: &[Provider], options: RunOptions) -> Option<tokio::sync::mpsc::UnboundedReceiver<ApiEvent>>;
    pub fn apply(&mut self, event: ApiEvent); // игнорирует события старого generation
    pub fn cancel(&mut self);                  // abort задач, generation += 1, started_at = None
    pub fn is_finished(&self) -> bool;         // discovery завершён и все results терминальные
    pub fn pending(&self) -> usize;            // число нетерминальных results
    pub fn elapsed(&self) -> Option<Duration>;
}
pub fn round_robin_models(groups: &[Vec<String>]) -> Vec<(usize, String)>
```
Поведение discovery/очереди/семафора/прогресса/таймаутов — 1:1 как в исходном `app.rs` (`start_selected_run`, `spawn_model_tasks`, `apply_api_event`, `apply_models_loaded`, `apply_model_finished`, `forward_progress`). Провайдеры, не выбранные к запуску, в `RunState` не влияют: `start` получает уже отфильтрованный список выбранных провайдеров.

### summary.rs (новый, перенос логики из crates/provider-tui/src/summary.rs)
Только чистые данные и агрегация, без ratatui:
```rust
#[derive(Clone, Debug)]
pub struct ProviderSummary { pub name: String, pub total: usize, pub done: usize, pub errors: usize, pub average_tps: Option<f64>, pub best_model: Option<(String, f64)>, pub model_indices: Vec<usize> }
pub fn summarize(results: &[ResultEntry]) -> Vec<ProviderSummary>;
pub fn ordered_model_indices(results: &[ResultEntry]) -> Vec<usize>;
```
Сортировка: Done по убыванию TPS, затем Running, Waiting, Error (как было).

### settings.rs (новый)
```rust
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedOptions { pub filters: Vec<String>, pub prompt: String, pub max_tokens: u32, pub concurrency: usize, pub timeout_secs: f64 }
impl Default // из RunOptions::default()
impl SavedOptions { pub fn from_options(&RunOptions) -> Self; pub fn to_options(&self) -> Result<RunOptions, ConfigError> }
pub fn default_settings_path() -> PathBuf // env PROVIDER_TUI_SETTINGS или ~/.provider_tui_settings.json (expand_home)
pub fn load_settings(path: &Path) -> Result<Option<SavedOptions>, ConfigError> // нет файла → Ok(None)
pub fn save_settings(path: &Path, options: &SavedOptions) -> Result<(), ConfigError> // create_dir_all + atomic tmp/rename
```
`to_options` валидирует: concurrency > 0, max_tokens > 0, timeout_secs конечный > 0 и переводится в `Duration`; иначе `ConfigError::Invalid` (по-русски).

### history.rs (новый)
```rust
pub fn default_history_path() -> PathBuf // env PROVIDER_TUI_HISTORY или ~/.provider_tui_history.jsonl
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HistoryMetrics { pub ttft_ms: Option<u64>, pub generation_ms: Option<u64>, pub total_ms: Option<u64>, pub tokens: u64, pub reasoning: u64, pub prompt_tokens: u64, pub chunks: u64, pub stream: bool }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HistoryEntry { pub provider: String, pub model: String, pub status: String /* "done" | "error" | "waiting" | "running" */, pub metrics: HistoryMetrics, pub error: Option<String> }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HistoryRecord { pub id: String, pub started_at_ms: u64, pub duration_ms: u64, pub options: SavedOptions, pub results: Vec<HistoryEntry> }
impl HistoryRecord {
    pub fn from_run(id: String, started_at_ms: u64, duration_ms: u64, options: &RunOptions, results: &[ResultEntry]) -> Self;
}
pub fn now_ms() -> u64; // SystemTime since UNIX_EPOCH в мс
pub fn append_record(path: &Path, record: &HistoryRecord) -> Result<(), ConfigError>; // JSON-строка + \n, create_dir_all
pub fn load_history(path: &Path) -> Result<Vec<HistoryRecord>, ConfigError>;          // нет файла → пусто; битые строки пропускать
pub fn remove_record(path: &Path, id: &str) -> Result<bool, ConfigError>;             // true если запись была удалена; атомарная перезапись
pub fn export_json(path: &Path, record: &HistoryRecord) -> Result<(), ConfigError>;   // pretty JSON
pub fn export_csv(path: &Path, record: &HistoryRecord) -> Result<(), ConfigError>;    // колонки: provider,model,status,ttft_ms,generation_ms,total_ms,tokens,reasoning,prompt_tokens,tps,error; tps = tokens/total_ms*1000 (2 знака) или пусто; корректное CSV-экранирование
```

### secrets.rs (новый)
```rust
pub const KEYRING_SERVICE: &str = "provider-tui";
#[derive(Debug)] pub struct SecretError(pub String);
impl fmt::Display + std::error::Error
pub trait SecretStore: Send + Sync { fn get(&self, account: &str) -> Result<Option<String>, SecretError>; fn set(&self, account: &str, secret: &str) -> Result<(), SecretError>; fn delete(&self, account: &str) -> Result<(), SecretError>; }
pub struct KeyringStore;                  // keyring crate feature "v1": keyring::v1::Entry::new(KEYRING_SERVICE, account); NoEntry → Ok(None)/Ok(())
pub struct MemorySecrets { ... }          // in-memory реализация для тестов; impl Default
pub struct ProviderStore { path: PathBuf, secrets: Option<Box<dyn SecretStore>> }
impl ProviderStore {
    pub fn plaintext(path: PathBuf) -> Self;
    pub fn keyring(path: PathBuf) -> Self;
    pub fn with_secrets(path: PathBuf, secrets: impl SecretStore + 'static) -> Self;
    pub fn path(&self) -> &Path;
    pub fn load(&self) -> Result<Vec<Provider>, ConfigError>;   // read_providers; пустые api_key подтягиваются из secrets; затем validate всех
    pub fn save(&self, providers: &[Provider]) -> Result<(), ConfigError>;
    pub fn migrate(&self) -> Result<usize, ConfigError>;       // переносит plaintext-ключи из JSON в secrets, очищает их в JSON; возвращает число перенесённых; без secrets → Ok(0)
    pub fn delete_secret(&self, account: &str) -> Result<(), SecretError>;
}
```
Поведение `save` для keyring-режима: сначала записать все ключи в secrets; если запись хоть одного упала — fallback на `save_store` (plaintext в JSON), ничего не теряем. Если все записались — удалить устаревшие секреты (аккаунты из старого JSON, которых нет в новом списке), записать JSON с пустыми `api_key` через `write_providers`. Ошибка secret при `load` маппится в `ConfigError::Invalid("хранилище ключей недоступно: ...")`.

## Контракт provider-tui

- `app.rs`: убрать локальные определения `RunOptions`, `RunStatus`, `ResultEntry`, `ApiEvent`, `forward_progress`, `round_robin_models`; импортировать из `provider_core::{api, config, run}`.
  `App` держит `run: RunState` (публичные `results`/`started_at` можно оставить как делегаты или заменить использования на `self.run.results` — на усмотрение исполнителя, но `pub results: Vec<ResultEntry>` не дублировать!). Проще: заменить поле `results` на доступ через методы/поле `run`; обновить `ui.rs`, `summary.rs` и тесты.
- `App` использует `provider_core::config::{save_store, load_store}` (провайдеры TUI остаются plaintext-совместимыми — поведение TUI не ломаем).
- `cli.rs`: `RunOptions` из core; `expand_home` из core; флаги/переменные окружения прежние.
- `summary.rs`: оставить только рендер и `summary_cursor_offset`; агрегацию брать из `provider_core::summary`.
- Русификация пользовательских строк: заголовки таблиц (`Провайдер`, `Модель`, `Статус`, `TTFT`, `Генерация`, `Токены`, `Скорость` и т.п.), статусы (`Ожидание`, `Выполнение`, `Готово`, `Ошибка`), подписи форм (`Имя`, `Base URL`, `API-ключ`), строка деталей (`Статус: Ошибка` вместо `Error`), `provider name must be unique` → русский. Английские CLI-флаги не трогать.
- Тесты TUI обновить под новые пути/строки; поведенческие тесты сохранить.

## Контракт provider-gui (QML + CXX-Qt 0.10)

- `crates/provider-gui`: `build.rs` с `CxxQtBuilder::new_qml_module(QmlModule::new("ProviderTui").qml_file(...))` (URI `ProviderTui`, версия 1.0), `src/main.rs`, `src/bridge.rs` (`#[cxx_qt::bridge]`), `qml/`.
- Приложение: `QGuiApplication`, `QQmlApplicationEngine`, загрузка `qrc:/qt/qml/ProviderTui/qml/main.qml`. Стиль Qt Quick Controls — Basic с кастомной темой (без нативного Windows-стиля, чтобы дизайн был единым и анимируемым) + `QQuickStyle::setStyle("Basic")` до создания приложения.
- Окно: безрамочное/кастомный заголовок или стандартная рамка — на усмотрение исполнителя; приоритет: тёмная тема, плавные анимации, glass-эффекты (MultiEffect blur/shadow), анимированные переходы между экранами (StackView/States+Transitions), анимированные прогресс и счётчики, графики TPS/TTFT (QtQuick.Shapes/Canvas — без QtCharts из-за лицензии).
- Бэкенд-мост (Rust QObject `Backend`): свойства QVariantList/QString для провайдеров, результатов, истории, настроек; сигналы для событий; invokables для CRUD/запуска/отмены/экспорта/настроек/миграции ключей. Токийский рантайм живёт в Rust (поток или `Runtime::new` в `main` + задачи), события в Qt-поток — через `CxxQtThread::queue` или `qt_thread()` из `cxx_qt::Threading`/`cxx_qt::QObject` (см. docs CXX-Qt; проверить API 0.10 в docs.rs).
- Экраны: **Провайдеры** (список, добавление/редактирование/удаление, маскированный ключ), **Проверка** (настройки запуска: prompt, max_tokens, concurrency, timeout, фильтры моделей; выбор провайдеров; кнопки Запуск/Отмена; таблица результатов по провайдерам; панель деталей), **История** (список запусков, детали, экспорт JSON/CSV, удаление), **Настройки** (дефолты + статус keyring/миграция).
- Русский UI.

## Проверка (TDD/приёмка)

- `cargo test -p provider-core` — зелёные, включая новые тесты `settings`, `history`, `secrets`, `run`.
- `cargo test -p provider-tui` — зелёные, поведение сохранено.
- `cargo test --workspace` — зелёные.
- `cargo build -p provider-gui` с `QMAKE=C:/Qt/6.10.3/msvc2022_64/bin/qmake.exe`; запуск GUI и smoke-скриншот.
- `git status` чистый, коммиты по Conventional Commits, пуш в `origin master` через `gh` (аккаунт `z3r0xc`).
