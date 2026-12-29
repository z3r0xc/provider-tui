use provider_core::{
    config::ConfigError,
    run::RunOptions,
    settings::SavedOptions,
};
use std::time::Duration;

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
