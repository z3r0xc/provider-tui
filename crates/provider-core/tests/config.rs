use provider_core::config::{ConfigError, Provider, load_store, provider_name, save_store};
use std::{fs, io, path::PathBuf};

fn temp_config(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("provider-tui-{}-{name}.json", std::process::id()))
}

fn provider(name: &str, base_url: &str, api_key: &str) -> Provider {
    Provider {
        name: name.into(),
        base_url: base_url.into(),
        api_key: api_key.into(),
    }
}

#[test]
fn masks_ascii_keys_without_exposing_the_middle() {
    let provider = provider("samp", "https://api.samp.team/v1", "12345678-secret-tail");
    assert_eq!(provider.masked_key(), "12345678…tail");
    assert_eq!(
        provider.endpoint("models").unwrap().as_str(),
        "https://api.samp.team/v1/models"
    );
}

#[test]
fn missing_store_is_empty_and_saved_store_round_trips() {
    let path = temp_config("round-trip");
    let _ = fs::remove_file(&path);
    assert!(load_store(&path).unwrap().is_empty());
    let providers = vec![Provider {
        name: "local".into(),
        base_url: "http://127.0.0.1:8080/v1".into(),
        api_key: "test-only-key".into(),
    }];
    save_store(&path, &providers).unwrap();
    assert_eq!(load_store(&path).unwrap(), providers);
    let replacement = vec![provider(
        "replacement",
        "https://api.example.com/v1",
        "changed-test-only-key",
    )];
    save_store(&path, &replacement).unwrap();
    assert_eq!(load_store(&path).unwrap(), replacement);
    fs::remove_file(path).unwrap();
}

#[test]
fn missing_name_is_derived_from_the_base_url() {
    let path = temp_config("derived-name");
    fs::write(
        &path,
        "[{\"base_url\":\"https://api.example.com/v1\",\"api_key\":\"test-only-key\"}]",
    )
    .unwrap();
    let providers = load_store(&path).unwrap();
    assert_eq!(providers[0].name, "example");
    fs::remove_file(path).unwrap();
}

#[test]
fn derives_stable_names_and_rejects_userinfo() {
    assert_eq!(provider_name("https://api.example.com/v1"), "example");
    assert_eq!(provider_name("http://127.0.0.1:8080/v1"), "127.0.0.1");
    assert_eq!(provider_name("https://[2001:db8::1]/v1"), "2001:db8::1");
    let invalid = provider("bad", "https://user:secret@example.com/v1", "test-only-key");
    assert!(invalid.validate().is_err());
}

#[test]
fn config_errors_describe_their_causes() {
    let io_error = ConfigError::from(io::Error::new(io::ErrorKind::PermissionDenied, "denied"));
    assert_eq!(
        io_error.to_string(),
        "ошибка ввода-вывода конфигурации: denied"
    );
    let json_error = serde_json::from_str::<Vec<Provider>>("not json").unwrap_err();
    assert!(
        ConfigError::from(json_error)
            .to_string()
            .starts_with("некорректный JSON конфигурации:")
    );
    assert_eq!(
        ConfigError::Invalid("bad config".into()).to_string(),
        "bad config"
    );
}
