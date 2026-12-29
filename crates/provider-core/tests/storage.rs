use provider_core::{
    config::{ConfigError, Provider},
    history::HistoryRecord,
    run::{ResultEntry, RunOptions, RunStatus},
    secrets::{MemorySecrets, SecretError, SecretStore},
    settings::SavedOptions,
    storage::{
        EncryptedDb, KeyMode, LegacySources, import_legacy_into, keyfile_path,
    },
};
use std::{fs, path::PathBuf, sync::Arc};

struct FailingSecrets;

impl SecretStore for FailingSecrets {
    fn get(&self, _account: &str) -> Result<Option<String>, SecretError> {
        Err(SecretError("keyring unavailable".into()))
    }

    fn set(&self, _account: &str, _secret: &str) -> Result<(), SecretError> {
        Err(SecretError("keyring unavailable".into()))
    }

    fn delete(&self, _account: &str) -> Result<(), SecretError> {
        Err(SecretError("keyring unavailable".into()))
    }
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "provider-core-storage-{}-{name}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn provider(name: &str, api_key: &str) -> Provider {
    Provider {
        name: name.into(),
        base_url: "https://api.example.com/v1".into(),
        api_key: api_key.into(),
    }
}

fn record(id: &str) -> HistoryRecord {
    let mut entry = ResultEntry::new("acme".into(), "model".into());
    entry.status = RunStatus::Done;
    HistoryRecord::from_run(id.into(), 1_000, 2_000, &RunOptions::default(), &[entry])
}

fn memory_store(memory: &MemorySecrets) -> Arc<dyn SecretStore> {
    Arc::new(memory.clone())
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|window| window == needle)
}

#[test]
fn round_trips_providers_settings_and_history() {
    let dir = temp_dir("round-trip");
    let path = dir.join("providertui.db");
    let db = EncryptedDb::with_key(&path, [1u8; 32], KeyMode::Keyfile);
    assert!(db.load_providers().unwrap().is_empty());
    assert!(db.load_settings().unwrap().is_none());
    assert!(db.load_history().unwrap().is_empty());

    let providers = vec![provider("first", "key-first"), provider("second", "key-second")];
    db.save_providers(&providers).unwrap();
    let settings = SavedOptions {
        filters: vec!["glm".into()],
        prompt: "привет".into(),
        max_tokens: 32,
        concurrency: 4,
        timeout_secs: 30.5,
    };
    db.save_settings(&settings).unwrap();
    let first = record("run-1");
    let second = record("run-2");
    db.append_history(&first).unwrap();
    db.append_history(&second).unwrap();

    let reopened = EncryptedDb::with_key(&path, [1u8; 32], KeyMode::Keyfile);
    assert_eq!(reopened.load_providers().unwrap(), providers);
    assert_eq!(reopened.load_settings().unwrap(), Some(settings));
    assert_eq!(reopened.load_history().unwrap(), vec![first, second.clone()]);

    let replacement = vec![provider("replaced", "key-new")];
    reopened.save_providers(&replacement).unwrap();
    assert_eq!(reopened.load_providers().unwrap(), replacement);

    assert!(reopened.remove_history("run-1").unwrap());
    assert!(!reopened.remove_history("missing").unwrap());
    assert_eq!(reopened.load_history().unwrap(), vec![second]);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn disk_file_is_encrypted_with_expected_header() {
    let dir = temp_dir("encrypted");
    let path = dir.join("providertui.db");
    let db = EncryptedDb::with_key(&path, [2u8; 32], KeyMode::Keyfile);
    db.save_providers(&[provider("secret", "sk-very-secret-key")])
        .unwrap();
    db.save_settings(&SavedOptions {
        prompt: "top-secret-prompt".into(),
        ..SavedOptions::default()
    })
    .unwrap();
    db.append_history(&record("secret-history-id")).unwrap();

    let bytes = fs::read(&path).unwrap();
    assert!(bytes.starts_with(b"PTUIDB01"));
    assert!(!contains(&bytes, b"sk-very-secret-key"));
    assert!(!contains(&bytes, b"top-secret-prompt"));
    assert!(!contains(&bytes, b"secret-history-id"));
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn nonce_differs_between_writes() {
    let dir = temp_dir("nonce");
    let path = dir.join("providertui.db");
    let db = EncryptedDb::with_key(&path, [3u8; 32], KeyMode::Keyfile);
    db.save_providers(&[provider("first", "key-one")]).unwrap();
    let before = fs::read(&path).unwrap();
    db.save_providers(&[provider("second", "key-two")]).unwrap();
    let after = fs::read(&path).unwrap();
    assert_ne!(before[8..32], after[8..32]);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn wrong_key_and_corrupt_file_fail_without_overwriting() {
    let dir = temp_dir("wrong-key");
    let path = dir.join("providertui.db");
    let db = EncryptedDb::with_key(&path, [4u8; 32], KeyMode::Keyfile);
    let providers = vec![provider("local", "key")];
    db.save_providers(&providers).unwrap();
    let original = fs::read(&path).unwrap();

    let wrong = EncryptedDb::with_key(&path, [5u8; 32], KeyMode::Keyfile);
    let error = wrong.load_providers().unwrap_err();
    assert!(
        matches!(&error, ConfigError::Invalid(message) if message.starts_with("не удалось расшифровать базу данных:"))
    );
    assert_eq!(fs::read(&path).unwrap(), original);

    let corrupt_path = dir.join("corrupt.db");
    fs::write(&corrupt_path, b"not an encrypted db").unwrap();
    let corrupt = EncryptedDb::with_key(&corrupt_path, [4u8; 32], KeyMode::Keyfile);
    assert!(matches!(
        corrupt.load_providers().unwrap_err(),
        ConfigError::Invalid(_)
    ));
    assert_eq!(fs::read(&corrupt_path).unwrap(), b"not an encrypted db");
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn existing_db_without_available_key_errors_and_does_not_create_key() {
    let dir = temp_dir("missing-key");
    let path = dir.join("providertui.db");
    let db = EncryptedDb::with_key(&path, [6u8; 32], KeyMode::Keyfile);
    db.save_providers(&[provider("local", "key")]).unwrap();

    let memory = MemorySecrets::default();
    let error = EncryptedDb::open_with_secrets(&path, memory_store(&memory)).unwrap_err();
    assert!(
        matches!(&error, ConfigError::Invalid(message) if message.starts_with("ключ шифрования базы данных не найден"))
    );
    assert!(!keyfile_path(&path).exists());
    assert_eq!(memory.get("db-key").unwrap(), None);
    assert_eq!(db.load_providers().unwrap().len(), 1);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn new_db_stores_generated_key_in_keyring_and_reopens() {
    let dir = temp_dir("keyring");
    let path = dir.join("providertui.db");
    let memory = MemorySecrets::default();
    let db = EncryptedDb::open_with_secrets(&path, memory_store(&memory)).unwrap();
    assert_eq!(db.key_mode(), KeyMode::Keyring);
    assert!(memory.get("db-key").unwrap().is_some());
    assert!(!keyfile_path(&path).exists());
    db.save_providers(&[provider("local", "key")]).unwrap();

    let reopened = EncryptedDb::open_with_secrets(&path, memory_store(&memory)).unwrap();
    assert_eq!(reopened.key_mode(), KeyMode::Keyring);
    assert_eq!(reopened.load_providers().unwrap().len(), 1);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn unavailable_keyring_falls_back_to_keyfile() {
    let dir = temp_dir("fallback");
    let path = dir.join("providertui.db");
    let db = EncryptedDb::open_with_secrets(&path, Arc::new(FailingSecrets)).unwrap();
    assert_eq!(db.key_mode(), KeyMode::Keyfile);
    assert!(keyfile_path(&path).exists());
    db.save_providers(&[provider("local", "key")]).unwrap();

    let reopened = EncryptedDb::open_with_secrets(&path, Arc::new(FailingSecrets)).unwrap();
    assert_eq!(reopened.key_mode(), KeyMode::Keyfile);
    assert_eq!(reopened.load_providers().unwrap().len(), 1);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn promote_moves_key_to_keyring_and_removes_keyfile() {
    let dir = temp_dir("promote");
    let path = dir.join("providertui.db");
    let db = EncryptedDb::open_with_secrets(&path, Arc::new(FailingSecrets)).unwrap();
    db.save_providers(&[provider("local", "key")]).unwrap();
    assert!(keyfile_path(&path).exists());

    let memory = MemorySecrets::default();
    let keyfile_db = EncryptedDb::open_with_secrets(&path, memory_store(&memory)).unwrap();
    assert_eq!(keyfile_db.key_mode(), KeyMode::Keyfile);
    assert!(keyfile_db.promote_key_to_keyring().unwrap());
    assert_eq!(keyfile_db.key_mode(), KeyMode::Keyring);
    assert!(!keyfile_path(&path).exists());
    assert!(memory.get("db-key").unwrap().is_some());
    assert!(!keyfile_db.promote_key_to_keyring().unwrap());

    let reopened = EncryptedDb::open_with_secrets(&path, memory_store(&memory)).unwrap();
    assert_eq!(reopened.key_mode(), KeyMode::Keyring);
    assert_eq!(reopened.load_providers().unwrap().len(), 1);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn legacy_import_fills_keys_writes_db_and_removes_sources() {
    let dir = temp_dir("legacy");
    let providers_path = dir.join("providers.json");
    let settings_path = dir.join("settings.json");
    let history_path = dir.join("history.jsonl");
    fs::write(
        &providers_path,
        r#"[{"name":"local","base_url":"http://127.0.0.1:8080/v1","api_key":""},{"base_url":"https://api.example.com/v1","api_key":"explicit-key"}]"#,
    )
    .unwrap();
    let settings = SavedOptions {
        filters: vec!["kimi".into()],
        prompt: "legacy-prompt".into(),
        max_tokens: 64,
        concurrency: 2,
        timeout_secs: 15.0,
    };
    fs::write(&settings_path, serde_json::to_string(&settings).unwrap()).unwrap();
    let first = record("run-1");
    let second = record("run-2");
    fs::write(
        &history_path,
        format!(
            "{}\nnot a json line\n{}\n",
            serde_json::to_string(&first).unwrap(),
            serde_json::to_string(&second).unwrap()
        ),
    )
    .unwrap();

    let memory = MemorySecrets::default();
    memory.set("local", "keyring-legacy-key").unwrap();
    let db_path = dir.join("providertui.db");
    let db = EncryptedDb::with_key(&db_path, [7u8; 32], KeyMode::Keyfile);
    import_legacy_into(
        &db,
        &LegacySources {
            providers: providers_path.clone(),
            settings: settings_path.clone(),
            history: history_path.clone(),
            secrets: Some(memory_store(&memory)),
        },
    )
    .unwrap();

    let providers = db.load_providers().unwrap();
    assert_eq!(providers.len(), 2);
    assert_eq!(providers[0].name, "local");
    assert_eq!(providers[0].api_key, "keyring-legacy-key");
    assert_eq!(providers[1].name, "example");
    assert_eq!(providers[1].api_key, "explicit-key");
    assert_eq!(db.load_settings().unwrap(), Some(settings));
    assert_eq!(db.load_history().unwrap(), vec![first, second]);
    assert!(!providers_path.exists());
    assert!(!settings_path.exists());
    assert!(!history_path.exists());
    assert_eq!(memory.get("local").unwrap(), None);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn concurrent_appends_keep_every_record() {
    let dir = temp_dir("concurrent");
    let path = dir.join("providertui.db");
    let db = Arc::new(EncryptedDb::with_key(&path, [8u8; 32], KeyMode::Keyfile));
    let threads: Vec<_> = (0..8)
        .map(|worker| {
            let db = db.clone();
            std::thread::spawn(move || {
                for index in 0..5 {
                    db.append_history(&record(&format!("run-{worker}-{index}")))
                        .unwrap();
                }
            })
        })
        .collect();
    for thread in threads {
        thread.join().unwrap();
    }
    let records = db.load_history().unwrap();
    assert_eq!(records.len(), 40);
    let mut ids: Vec<&str> = records.iter().map(|record| record.id.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 40);

    let bytes = fs::read(&path).unwrap();
    assert!(bytes.starts_with(b"PTUIDB01"));
    let _ = fs::remove_dir_all(dir);
}

#[cfg(unix)]
#[test]
fn unix_permissions_are_restricted() {
    use std::os::unix::fs::PermissionsExt;
    let parent = temp_dir("permissions");
    let dir = parent.join("providertui");
    let path = dir.join("providertui.db");
    let db = EncryptedDb::with_key(&path, [9u8; 32], KeyMode::Keyfile);
    db.save_providers(&[provider("local", "key")]).unwrap();
    let dir_mode = fs::metadata(&dir).unwrap().permissions().mode() & 0o777;
    let file_mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    assert_eq!(dir_mode, 0o700);
    assert_eq!(file_mode, 0o600);
    let _ = fs::remove_dir_all(parent);
}

