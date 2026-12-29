use provider_core::{
    config::ConfigError,
    run::RunOptions,
    settings::{SavedOptions, load_settings, save_settings},
};
use std::{
    fs,
    path::PathBuf,
    time::Duration,
};

fn temp_path(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "provider-core-settings-{}-{name}.json",
        std::process::id()
    ))
}

#[test]
fn defaults_match_run_options_and_round_trip() {
    let defaults = SavedOptions::default();
    assert_eq!(defaults, SavedOptions::from_options(&RunOptions::default()));
    let options = RunOptions {
        filters: vec!["kimi".into()],
        prompt: "тест".into(),
        max_tokens: 64,
        concurrency: 2,
        timeout: Duration::from_millis(1500),
    };
    let saved = SavedOptions::from_options(&options);
    let restored = saved.to_options().unwrap();
    assert_eq!(restored.filters, vec!["kimi"]);
    assert_eq!(restored.prompt, "тест");
    assert_eq!(restored.max_tokens, 64);
    assert_eq!(restored.concurrency, 2);
    assert_eq!(restored.timeout, Duration::from_millis(1500));
}

#[test]
fn missing_settings_file_returns_none_and_save_load_round_trips() {
    let path = temp_path("round-trip");
    let _ = fs::remove_file(&path);
    assert!(load_settings(&path).unwrap().is_none());

    let saved = SavedOptions {
        filters: vec!["glm".into()],
        prompt: "привет".into(),
        max_tokens: 32,
        concurrency: 4,
        timeout_secs: 30.5,
    };
    save_settings(&path, &saved).unwrap();
    assert_eq!(load_settings(&path).unwrap(), Some(saved));
    assert!(!path.with_extension("json.tmp").exists());
    fs::remove_file(path).unwrap();
}

#[test]
fn rejects_invalid_concurrency_max_tokens_and_timeout() {
    let invalid = |mutate: &dyn Fn(&mut SavedOptions)| {
        let mut options = SavedOptions::default();
        mutate(&mut options);
        let error = options.to_options().unwrap_err();
        assert!(matches!(error, ConfigError::Invalid(_)));
        error.to_string()
    };
    assert!(invalid(&|options| options.concurrency = 0).contains("concurrency"));
    assert!(invalid(&|options| options.max_tokens = 0).contains("max_tokens"));
    assert!(invalid(&|options| options.timeout_secs = 0.0).contains("таймаут"));
    assert!(invalid(&|options| options.timeout_secs = -1.0).contains("таймаут"));
    assert!(invalid(&|options| options.timeout_secs = f64::NAN).contains("таймаут"));
    assert!(invalid(&|options| options.timeout_secs = f64::INFINITY).contains("таймаут"));
}

#[test]
fn invalid_settings_json_reports_json_error() {
    let path = temp_path("bad-json");
    fs::write(&path, "not json").unwrap();
    assert!(matches!(
        load_settings(&path).unwrap_err(),
        ConfigError::Json(_)
    ));
    fs::remove_file(path).unwrap();
}
