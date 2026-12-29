use provider_core::{
    config::{ConfigError, Provider, write_providers},
    secrets::{MemorySecrets, ProviderStore, SecretError, SecretStore},
};
use std::{fs, path::PathBuf};

fn temp_path(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "provider-core-secrets-{}-{name}.json",
        std::process::id()
    ))
}

fn provider(name: &str, api_key: &str) -> Provider {
    Provider {
        name: name.into(),
        base_url: "http://127.0.0.1:8080/v1".into(),
        api_key: api_key.into(),
    }
}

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

#[test]
fn plaintext_store_round_trips_through_json() {
    let path = temp_path("plaintext");
    let store = ProviderStore::plaintext(path.clone());
    assert_eq!(store.path(), path.as_path());
    let providers = vec![provider("local", "test-only-key")];
    store.save(&providers).unwrap();
    assert_eq!(store.load().unwrap(), providers);
    fs::remove_file(path).unwrap();
}

#[test]
fn memory_secrets_strip_keys_from_json_and_restore_on_load() {
    let path = temp_path("memory");
    let memory = MemorySecrets::default();
    let store = ProviderStore::with_secrets(path.clone(), memory.clone());
    let providers = vec![provider("local", "test-only-key")];
    store.save(&providers).unwrap();

    let text = fs::read_to_string(&path).unwrap();
    assert!(!text.contains("test-only-key"));
    assert!(text.contains("\"api_key\": \"\""));
    assert_eq!(
        memory.get("local").unwrap(),
        Some("test-only-key".into())
    );
    assert_eq!(store.load().unwrap(), providers);
    fs::remove_file(path).unwrap();
}

#[test]
fn failing_secret_store_falls_back_to_plaintext_json() {
    let path = temp_path("fallback");
    let store = ProviderStore::with_secrets(path.clone(), FailingSecrets);
    let providers = vec![provider("local", "test-only-key")];
    store.save(&providers).unwrap();

    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("test-only-key"));
    assert_eq!(store.load().unwrap(), providers);
    fs::remove_file(path).unwrap();
}

#[test]
fn migrate_moves_plaintext_keys_and_clears_json() {
    let path = temp_path("migrate");
    let providers = vec![provider("local", "test-only-key")];
    write_providers(&path, &providers).unwrap();

    let memory = MemorySecrets::default();
    let store = ProviderStore::with_secrets(path.clone(), memory.clone());
    assert_eq!(store.migrate().unwrap(), 1);

    let text = fs::read_to_string(&path).unwrap();
    assert!(!text.contains("test-only-key"));
    assert!(text.contains("\"api_key\": \"\""));
    assert_eq!(
        memory.get("local").unwrap(),
        Some("test-only-key".into())
    );
    assert_eq!(store.load().unwrap(), providers);
    assert_eq!(store.migrate().unwrap(), 0);
    fs::remove_file(path).unwrap();
}

#[test]
fn plaintext_migrate_is_a_no_op() {
    let path = temp_path("migrate-plain");
    let providers = vec![provider("local", "test-only-key")];
    write_providers(&path, &providers).unwrap();
    let store = ProviderStore::plaintext(path.clone());
    assert_eq!(store.migrate().unwrap(), 0);
    assert_eq!(store.load().unwrap(), providers);
    fs::remove_file(path).unwrap();
}

#[test]
fn deleting_a_provider_removes_its_stale_secret() {
    let path = temp_path("stale");
    let memory = MemorySecrets::default();
    let store = ProviderStore::with_secrets(path.clone(), memory.clone());
    let first = provider("first", "key-first");
    let second = provider("second", "key-second");
    store.save(&[first.clone(), second]).unwrap();
    assert_eq!(memory.get("second").unwrap(), Some("key-second".into()));

    store.save(std::slice::from_ref(&first)).unwrap();
    assert_eq!(memory.get("first").unwrap(), Some("key-first".into()));
    assert_eq!(memory.get("second").unwrap(), None);
    assert_eq!(store.load().unwrap(), vec![first]);
    fs::remove_file(path).unwrap();
}

#[test]
fn delete_secret_removes_and_reports_errors() {
    let path = temp_path("delete-secret");
    let memory = MemorySecrets::default();
    let store = ProviderStore::with_secrets(path.clone(), memory.clone());
    store.save(&[provider("local", "test-only-key")]).unwrap();

    store.delete_secret("local").unwrap();
    assert_eq!(memory.get("local").unwrap(), None);
    fs::remove_file(path).unwrap();

    let failing = ProviderStore::with_secrets(temp_path("delete-failing"), FailingSecrets);
    assert!(failing.delete_secret("local").is_err());
    let plaintext = ProviderStore::plaintext(temp_path("delete-plain"));
    assert!(plaintext.delete_secret("local").is_ok());
}

#[test]
fn keyring_errors_map_to_config_error() {
    let path = temp_path("keyring-error");
    write_providers(&path, &[provider("local", "")]).unwrap();
    let store = ProviderStore::with_secrets(path.clone(), FailingSecrets);
    let error = store.load().unwrap_err();
    assert!(matches!(
        &error,
        ConfigError::Invalid(message)
            if message.starts_with("хранилище ключей недоступно:")
    ));
    fs::remove_file(path).unwrap();
}

#[test]
fn failed_migration_keeps_plaintext_keys_in_json() {
    let path = temp_path("migrate-fail");
    let providers = vec![provider("local", "test-only-key")];
    write_providers(&path, &providers).unwrap();
    let store = ProviderStore::with_secrets(path.clone(), FailingSecrets);
    let error = store.migrate().unwrap_err();
    assert!(matches!(error, ConfigError::Invalid(_)));
    assert!(fs::read_to_string(&path).unwrap().contains("test-only-key"));
    fs::remove_file(path).unwrap();
}
