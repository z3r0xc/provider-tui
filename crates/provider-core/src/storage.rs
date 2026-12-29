use crate::{
    config::{ConfigError, Provider, expand_home, provider_name},
    history::HistoryRecord,
    secrets::{KeyringStore, SecretError, SecretStore},
    settings::SavedOptions,
};
use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use chacha20poly1305::{
    XChaCha20Poly1305, XNonce,
    aead::{Aead, Payload},
    KeyInit,
};
use rusqlite::{Connection, MAIN_DB, params};
use std::{
    collections::HashMap,
    env, fmt, fs, io,
    path::{Path, PathBuf},
    sync::{
        Arc, LazyLock, Mutex,
        atomic::{AtomicU8, Ordering},
    },
};

pub const DB_FILE_NAME: &str = "providertui.db";
pub const KEY_FILE_NAME: &str = "db.key";
pub const DB_KEY_ACCOUNT: &str = "db-key";

const MAGIC: &[u8] = b"PTUIDB01";
const NONCE_LEN: usize = 24;
const KEY_LEN: usize = 32;
const LEGACY_PROVIDERS: &str = "~/.provider_tui.json";
const LEGACY_SETTINGS: &str = "~/.provider_tui_settings.json";
const LEGACY_HISTORY: &str = "~/.provider_tui_history.jsonl";

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS providers (
  id INTEGER PRIMARY KEY,
  name TEXT NOT NULL UNIQUE,
  base_url TEXT NOT NULL,
  api_key TEXT NOT NULL DEFAULT ''
);
CREATE TABLE IF NOT EXISTS settings (
  id INTEGER PRIMARY KEY CHECK (id = 1),
  data TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS history (
  id TEXT PRIMARY KEY,
  started_at_ms INTEGER NOT NULL,
  seq INTEGER NOT NULL,
  data TEXT NOT NULL
);
";

pub fn default_db_path() -> PathBuf {
    env::var_os("PROVIDER_TUI_DB")
        .map(PathBuf::from)
        .unwrap_or_else(|| expand_home(PathBuf::from("~/.providertui").join(DB_FILE_NAME)))
}

pub fn db_dir(path: &Path) -> PathBuf {
    match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.to_path_buf(),
        _ => PathBuf::from("."),
    }
}

pub fn keyfile_path(db_path: &Path) -> PathBuf {
    db_dir(db_path).join(KEY_FILE_NAME)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum KeyMode {
    Keyring = 0,
    Keyfile = 1,
    Unavailable = 2,
}

impl KeyMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Keyring => "keyring",
            Self::Keyfile => "keyfile",
            Self::Unavailable => "unavailable",
        }
    }

    fn from_u8(value: u8) -> Self {
        match value {
            0 => Self::Keyring,
            1 => Self::Keyfile,
            _ => Self::Unavailable,
        }
    }
}

/// Secrets store kept by `with_key` and used when tests or a forced keyfile mode must not
/// touch the real OS keyring.
struct UnavailableSecrets;

impl SecretStore for UnavailableSecrets {
    fn get(&self, _account: &str) -> Result<Option<String>, SecretError> {
        Err(SecretError("хранилище ключей недоступно".into()))
    }

    fn set(&self, _account: &str, _secret: &str) -> Result<(), SecretError> {
        Err(SecretError("хранилище ключей недоступно".into()))
    }

    fn delete(&self, _account: &str) -> Result<(), SecretError> {
        Err(SecretError("хранилище ключей недоступно".into()))
    }
}

#[derive(Clone)]
pub struct EncryptedDb {
    path: PathBuf,
    key: [u8; KEY_LEN],
    key_mode: Arc<AtomicU8>,
    secrets: Arc<dyn SecretStore>,
}

/// Explicit sources for legacy JSON/JSONL import (tests pass temporary paths).
pub struct LegacySources {
    pub providers: PathBuf,
    pub settings: PathBuf,
    pub history: PathBuf,
    pub secrets: Option<Arc<dyn SecretStore>>,
}

impl Default for LegacySources {
    fn default() -> Self {
        Self {
            providers: expand_home(PathBuf::from(LEGACY_PROVIDERS)),
            settings: expand_home(PathBuf::from(LEGACY_SETTINGS)),
            history: expand_home(PathBuf::from(LEGACY_HISTORY)),
            secrets: None,
        }
    }
}

impl EncryptedDb {
    pub fn open(path: &Path) -> Result<Self, ConfigError> {
        // shortcut: test/QA escape hatch to simulate an unavailable OS keyring without touching
        // the real credential store; remove if a dedicated test keyring backend becomes available.
        let secrets: Arc<dyn SecretStore> =
            if env::var("PROVIDER_TUI_KEYFILE_ONLY").is_ok_and(|value| value == "1") {
                Arc::new(UnavailableSecrets)
            } else {
                Arc::new(KeyringStore)
            };
        Self::open_with_secrets(path, secrets)
    }

    pub fn open_with_secrets(
        path: &Path,
        secrets: Arc<dyn SecretStore>,
    ) -> Result<Self, ConfigError> {
        let existed = path.exists();
        let (key, mode) = resolve_key(path, existed, secrets.as_ref())?;
        let db = Self {
            path: path.to_path_buf(),
            key,
            key_mode: Arc::new(AtomicU8::new(mode as u8)),
            secrets,
        };
        if !existed && is_default_import_target(path) {
            let sources = LegacySources {
                providers: expand_home(PathBuf::from(LEGACY_PROVIDERS)),
                settings: expand_home(PathBuf::from(LEGACY_SETTINGS)),
                history: expand_home(PathBuf::from(LEGACY_HISTORY)),
                secrets: Some(db.secrets.clone()),
            };
            import_legacy_into(&db, &sources)?;
        }
        Ok(db)
    }

    /// Test constructor: no keyring access, keys are never generated or promoted.
    pub fn with_key(path: &Path, key: [u8; KEY_LEN], mode: KeyMode) -> Self {
        Self::with_key_and_secrets(path, key, mode, Arc::new(UnavailableSecrets))
    }

    pub fn with_key_and_secrets(
        path: &Path,
        key: [u8; KEY_LEN],
        mode: KeyMode,
        secrets: Arc<dyn SecretStore>,
    ) -> Self {
        Self {
            path: path.to_path_buf(),
            key,
            key_mode: Arc::new(AtomicU8::new(mode as u8)),
            secrets,
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn key_mode(&self) -> KeyMode {
        KeyMode::from_u8(self.key_mode.load(Ordering::Relaxed))
    }

    pub fn load_providers(&self) -> Result<Vec<Provider>, ConfigError> {
        self.transact(false, |conn| {
            let mut statement =
                conn.prepare("SELECT name, base_url, api_key FROM providers ORDER BY id")?;
            let rows = statement.query_map([], |row| {
                Ok(Provider {
                    name: row.get(0)?,
                    base_url: row.get(1)?,
                    api_key: row.get(2)?,
                })
            })?;
            let mut providers = Vec::new();
            for provider in rows {
                providers.push(provider?);
            }
            Ok(providers)
        })
    }

    pub fn save_providers(&self, providers: &[Provider]) -> Result<(), ConfigError> {
        for provider in providers {
            provider.validate()?;
        }
        self.transact(true, |conn| {
            write_providers(conn, providers)?;
            Ok(())
        })
    }

    pub fn load_settings(&self) -> Result<Option<SavedOptions>, ConfigError> {
        self.transact(false, |conn| {
            let mut statement = conn.prepare("SELECT data FROM settings WHERE id = 1")?;
            let mut rows = statement.query([])?;
            let Some(row) = rows.next()? else {
                return Ok(None);
            };
            let data: String = row.get(0)?;
            Ok(Some(serde_json::from_str(&data)?))
        })
    }

    pub fn save_settings(&self, options: &SavedOptions) -> Result<(), ConfigError> {
        let data = serde_json::to_string(options)?;
        self.transact(true, |conn| {
            conn.execute(
                "INSERT INTO settings (id, data) VALUES (1, ?1)
                 ON CONFLICT(id) DO UPDATE SET data = excluded.data",
                params![data],
            )?;
            Ok(())
        })
    }

    pub fn load_history(&self) -> Result<Vec<HistoryRecord>, ConfigError> {
        self.transact(false, |conn| {
            let mut statement = conn.prepare("SELECT data FROM history ORDER BY seq")?;
            let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
            let mut records = Vec::new();
            for data in rows {
                records.push(serde_json::from_str::<HistoryRecord>(&data?)?);
            }
            Ok(records)
        })
    }

    pub fn append_history(&self, record: &HistoryRecord) -> Result<(), ConfigError> {
        let data = serde_json::to_string(record)?;
        self.transact(true, |conn| {
            let next: i64 = conn.query_row(
                "SELECT COALESCE(MAX(seq), 0) + 1 FROM history",
                [],
                |row| row.get(0),
            )?;
            conn.execute(
                "INSERT INTO history (id, started_at_ms, seq, data) VALUES (?1, ?2, ?3, ?4)",
                params![record.id, record.started_at_ms as i64, next, data],
            )?;
            Ok(())
        })
    }

    pub fn remove_history(&self, id: &str) -> Result<bool, ConfigError> {
        self.transact(true, |conn| {
            let changed = conn.execute("DELETE FROM history WHERE id = ?1", params![id])?;
            Ok(changed > 0)
        })
    }

    pub fn promote_key_to_keyring(&self) -> Result<bool, ConfigError> {
        if self.key_mode() == KeyMode::Keyring {
            return Ok(false);
        }
        self.secrets
            .set(DB_KEY_ACCOUNT, &encode_key(&self.key))
            .map_err(|error| ConfigError::Invalid(format!("хранилище ключей недоступно: {error}")))?;
        remove_if_exists(&keyfile_path(&self.path)).map_err(|error| {
            ConfigError::Invalid(format!("не удалось удалить файл ключа: {error}"))
        })?;
        self.key_mode
            .store(KeyMode::Keyring as u8, Ordering::Relaxed);
        Ok(true)
    }

    fn transact<R>(
        &self,
        write: bool,
        action: impl FnOnce(&mut Connection) -> Result<R, ConfigError>,
    ) -> Result<R, ConfigError> {
        let lock = path_lock(&self.path);
        let _guard = lock.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut connection = self.open_connection()?;
        let result = action(&mut connection)?;
        if write {
            let plain = {
                let data = connection.serialize(MAIN_DB)?;
                data.to_vec()
            };
            drop(connection);
            atomic_write(&self.path, &self.encrypt(&plain)?)?;
        }
        Ok(result)
    }

    fn open_connection(&self) -> Result<Connection, ConfigError> {
        let mut connection = Connection::open_in_memory()?;
        if self.path.exists() {
            let encrypted = fs::read(&self.path)?;
            let plain = self.decrypt(&encrypted)?;
            connection.deserialize_read_exact(MAIN_DB, &plain[..], plain.len(), false)?;
        }
        connection.execute_batch(SCHEMA)?;
        Ok(connection)
    }

    fn encrypt(&self, plain: &[u8]) -> Result<Vec<u8>, ConfigError> {
        let cipher = XChaCha20Poly1305::new_from_slice(&self.key)
            .map_err(|_| ConfigError::Invalid("некорректный ключ шифрования базы данных".into()))?;
        let mut nonce = [0u8; NONCE_LEN];
        getrandom::fill(&mut nonce)
            .map_err(|error| ConfigError::Invalid(format!("не удалось получить nonce: {error}")))?;
        let ciphertext = cipher
            .encrypt(
                XNonce::from_slice(&nonce),
                Payload {
                    msg: plain,
                    aad: MAGIC,
                },
            )
            .map_err(|_| ConfigError::Invalid("не удалось зашифровать базу данных".into()))?;
        let mut blob = Vec::with_capacity(MAGIC.len() + NONCE_LEN + ciphertext.len());
        blob.extend_from_slice(MAGIC);
        blob.extend_from_slice(&nonce);
        blob.extend_from_slice(&ciphertext);
        Ok(blob)
    }

    fn decrypt(&self, blob: &[u8]) -> Result<Vec<u8>, ConfigError> {
        let invalid = || {
            ConfigError::Invalid(format!(
                "не удалось расшифровать базу данных: {}",
                self.path.display()
            ))
        };
        if blob.len() < MAGIC.len() + NONCE_LEN + 16 || &blob[..MAGIC.len()] != MAGIC {
            return Err(invalid());
        }
        let nonce = &blob[MAGIC.len()..MAGIC.len() + NONCE_LEN];
        let ciphertext = &blob[MAGIC.len() + NONCE_LEN..];
        let cipher = XChaCha20Poly1305::new_from_slice(&self.key).map_err(|_| invalid())?;
        cipher
            .decrypt(
                XNonce::from_slice(nonce),
                Payload {
                    msg: ciphertext,
                    aad: MAGIC,
                },
            )
            .map_err(|_| invalid())
    }
}

pub fn import_legacy_into(
    db: &EncryptedDb,
    sources: &LegacySources,
) -> Result<(), ConfigError> {
    let providers_file = read_optional(&sources.providers)?;
    let settings_file = read_optional(&sources.settings)?;
    let history_file = read_optional(&sources.history)?;
    if providers_file.is_none() && settings_file.is_none() && history_file.is_none() {
        return Ok(());
    }

    let mut providers = Vec::new();
    if let Some(text) = providers_file {
        let mut parsed: Vec<Provider> = serde_json::from_str(&text)?;
        for provider in &mut parsed {
            if provider.name.trim().is_empty() {
                provider.name = provider_name(&provider.base_url);
            }
            if provider.api_key.is_empty()
                && let Some(secrets) = &sources.secrets
                && let Ok(Some(secret)) = secrets.get(&provider.name)
            {
                provider.api_key = secret;
            }
        }
        providers = parsed;
    }
    let settings = match settings_file {
        Some(text) => Some(serde_json::from_str::<SavedOptions>(&text)?),
        None => None,
    };
    let history: Vec<HistoryRecord> = history_file
        .map(|text| {
            text.lines()
                .filter_map(|line| serde_json::from_str::<HistoryRecord>(line).ok())
                .collect()
        })
        .unwrap_or_default();

    let settings_json = match &settings {
        Some(settings) => Some(serde_json::to_string(settings)?),
        None => None,
    };
    db.transact(true, |conn| {
        write_providers(conn, &providers)?;
        if let Some(data) = &settings_json {
            conn.execute(
                "INSERT INTO settings (id, data) VALUES (1, ?1)
                 ON CONFLICT(id) DO UPDATE SET data = excluded.data",
                params![data],
            )?;
        }
        let mut statement = conn.prepare(
            "INSERT OR REPLACE INTO history (id, started_at_ms, seq, data)
             VALUES (?1, ?2, ?3, ?4)",
        )?;
        for (index, record) in history.iter().enumerate() {
            statement.execute(params![
                record.id,
                record.started_at_ms as i64,
                index as i64 + 1,
                serde_json::to_string(record)?
            ])?;
        }
        Ok(())
    })?;

    let _ = remove_if_exists(&sources.providers);
    let _ = remove_if_exists(&sources.settings);
    let _ = remove_if_exists(&sources.history);
    if let Some(secrets) = &sources.secrets {
        for provider in &providers {
            let _ = secrets.delete(&provider.name);
        }
    }
    Ok(())
}

fn write_providers(conn: &Connection, providers: &[Provider]) -> Result<(), ConfigError> {
    conn.execute("DELETE FROM providers", [])?;
    let mut statement =
        conn.prepare("INSERT INTO providers (id, name, base_url, api_key) VALUES (?1, ?2, ?3, ?4)")?;
    for (index, provider) in providers.iter().enumerate() {
        statement.execute(params![
            index as i64 + 1,
            provider.name,
            provider.base_url,
            provider.api_key
        ])?;
    }
    Ok(())
}

fn resolve_key(
    path: &Path,
    existed: bool,
    secrets: &dyn SecretStore,
) -> Result<([u8; KEY_LEN], KeyMode), ConfigError> {
    let keyring_key = secrets.get(DB_KEY_ACCOUNT).ok().flatten();
    if existed {
        if let Some(text) = keyring_key {
            return Ok((decode_key(&text)?, KeyMode::Keyring));
        }
        if let Some(text) = read_keyfile(path)? {
            return Ok((decode_key(&text)?, KeyMode::Keyfile));
        }
        return Err(ConfigError::Invalid(format!(
            "ключ шифрования базы данных не найден: искомый ключ отсутствует в хранилище ОС и файле {}",
            keyfile_path(path).display()
        )));
    }
    if let Some(text) = keyring_key {
        return Ok((decode_key(&text)?, KeyMode::Keyring));
    }
    if let Some(text) = read_keyfile(path)? {
        return Ok((decode_key(&text)?, KeyMode::Keyfile));
    }
    let key = generate_key()?;
    let encoded = encode_key(&key);
    if secrets.set(DB_KEY_ACCOUNT, &encoded).is_ok() {
        return Ok((key, KeyMode::Keyring));
    }
    write_keyfile(path, &encoded)?;
    Ok((key, KeyMode::Keyfile))
}

fn is_default_import_target(path: &Path) -> bool {
    env::var_os("PROVIDER_TUI_DB").is_none()
        && path == expand_home(PathBuf::from("~/.providertui").join(DB_FILE_NAME))
}

fn generate_key() -> Result<[u8; KEY_LEN], ConfigError> {
    let mut key = [0u8; KEY_LEN];
    getrandom::fill(&mut key)
        .map_err(|error| ConfigError::Invalid(format!("не удалось получить ключ: {error}")))?;
    Ok(key)
}

fn encode_key(key: &[u8; KEY_LEN]) -> String {
    BASE64.encode(key)
}

fn decode_key(text: &str) -> Result<[u8; KEY_LEN], ConfigError> {
    let decoded = BASE64
        .decode(text.trim())
        .map_err(|_| ConfigError::Invalid("некорректный ключ шифрования базы данных".into()))?;
    decoded
        .try_into()
        .map_err(|_| ConfigError::Invalid("некорректный ключ шифрования базы данных".into()))
}

fn read_keyfile(db_path: &Path) -> Result<Option<String>, ConfigError> {
    match fs::read_to_string(keyfile_path(db_path)) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

fn write_keyfile(db_path: &Path, encoded: &str) -> Result<(), ConfigError> {
    let path = keyfile_path(db_path);
    let dir = db_dir(db_path);
    ensure_dir(&dir)?;
    let temporary = dir.join(format!("{KEY_FILE_NAME}.tmp"));
    let result = (|| -> Result<(), ConfigError> {
        fs::write(&temporary, encoded)?;
        #[cfg(unix)]
        set_mode(&temporary, 0o600)?;
        fs::rename(&temporary, &path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

fn read_optional(path: &Path) -> Result<Option<String>, ConfigError> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

fn remove_if_exists(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

fn ensure_dir(dir: &Path) -> Result<(), ConfigError> {
    if dir.exists() {
        return Ok(());
    }
    fs::create_dir_all(dir)?;
    #[cfg(unix)]
    set_mode(dir, 0o700)?;
    Ok(())
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), ConfigError> {
    let dir = db_dir(path);
    ensure_dir(&dir)?;
    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| DB_FILE_NAME.into());
    let temporary = dir.join(format!("{file_name}.tmp"));
    let result = (|| -> Result<(), ConfigError> {
        fs::write(&temporary, bytes)?;
        #[cfg(unix)]
        set_mode(&temporary, 0o600)?;
        fs::rename(&temporary, path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

#[cfg(unix)]
fn set_mode(path: &Path, mode: u32) -> Result<(), ConfigError> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(mode))?;
    Ok(())
}

static LOCKS: LazyLock<Mutex<HashMap<PathBuf, Arc<Mutex<()>>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn path_lock(path: &Path) -> Arc<Mutex<()>> {
    let parent = db_dir(path);
    let normalized_parent = fs::canonicalize(&parent).unwrap_or(parent);
    let key = normalized_parent.join(path.file_name().unwrap_or_default());
    let mut locks = LOCKS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    locks
        .entry(key)
        .or_insert_with(|| Arc::new(Mutex::new(())))
        .clone()
}

impl fmt::Debug for EncryptedDb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EncryptedDb")
            .field("path", &self.path)
            .field("key_mode", &self.key_mode())
            .finish_non_exhaustive()
    }
}

impl From<rusqlite::Error> for ConfigError {
    fn from(error: rusqlite::Error) -> Self {
        ConfigError::Invalid(format!("ошибка базы данных: {error}"))
    }
}
