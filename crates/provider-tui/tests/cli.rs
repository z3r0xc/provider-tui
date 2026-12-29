use clap::Parser;
use provider_core::config::Provider;
use provider_tui::cli::{Cli, into_app, resolve_providers};
use std::{fs, path::PathBuf, process::Command, time::Duration};

fn missing_store(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "provider-tui-cli-{}-{name}.json",
        std::process::id()
    ));
    let _ = fs::remove_file(&path);
    path
}

fn cli_with_missing_store(name: &str, args: &[&str]) -> Cli {
    let config = missing_store(name);
    let mut argv = vec!["provider-tui", "--config", config.to_str().unwrap()];
    argv.extend_from_slice(args);
    Cli::try_parse_from(argv).unwrap()
}

fn provider_names(providers: Vec<Provider>) -> Vec<String> {
    providers
        .into_iter()
        .map(|provider| provider.name)
        .collect()
}

fn assert_provider_fields(cli: &Cli, expected: &[(&str, &str, &str)]) {
    let providers = resolve_providers(cli).unwrap();
    assert_eq!(providers.len(), expected.len());
    for (provider, (name, base_url, api_key)) in providers.iter().zip(expected) {
        assert_eq!(provider.name, *name);
        assert_eq!(provider.base_url, *base_url);
        assert_eq!(provider.api_key, *api_key);
    }
}

#[test]
fn repeated_provider_flags_keep_their_pairs() {
    let cli = cli_with_missing_store(
        "repeated-pairs",
        &[
            "--provider",
            "https://one.example/v1",
            "key-one",
            "--provider",
            "https://two.example/v1",
            "key-two",
            "--models",
            "kimi",
            "glm",
            "-c",
            "5",
        ],
    );
    assert_provider_fields(
        &cli,
        &[
            ("one", "https://one.example/v1", "key-one"),
            ("two", "https://two.example/v1", "key-two"),
        ],
    );
    assert_eq!(cli.options().concurrency, 5);
    assert_eq!(cli.options().filters, vec!["kimi", "glm"]);
}

#[test]
fn zero_concurrency_is_rejected() {
    assert!(Cli::try_parse_from(["provider-tui", "-c", "0"]).is_err());
}

#[test]
fn empty_store_opens_the_provider_manager_instead_of_failing() {
    let cli = cli_with_missing_store("first-run-empty", &[]);
    assert!(resolve_providers(&cli).unwrap().is_empty());
    assert!(into_app(cli).unwrap().providers.is_empty());
}

#[test]
fn duplicate_derived_names_get_stable_suffixes() {
    let cli = cli_with_missing_store(
        "derived-names",
        &[
            "--provider",
            "https://api.example.com/v1",
            "key-one",
            "--provider",
            "https://example.com/v1",
            "key-two",
        ],
    );
    let names = provider_names(resolve_providers(&cli).unwrap());
    assert_eq!(names, vec!["example", "example-2"]);
}

#[test]
fn suffixes_skip_names_that_are_already_in_use() {
    let config = missing_store("suffix-collision");
    fs::write(
        &config,
        r#"[{"name":"example","base_url":"https://one.example/v1","api_key":"key-one"},{"name":"example-2","base_url":"https://two.example/v1","api_key":"key-two"},{"name":"example","base_url":"https://three.example/v1","api_key":"key-three"}]"#,
    )
    .unwrap();
    let cli = Cli::try_parse_from(["provider-tui", "--config", config.to_str().unwrap()]).unwrap();
    let providers = resolve_providers(&cli).unwrap();
    fs::remove_file(config).unwrap();
    let names = provider_names(providers);
    assert_eq!(names, vec!["example", "example-2", "example-3"]);
}

#[test]
fn run_options_defaults_and_short_flags_are_restored() {
    for (args, prompt, timeout) in [
        (
            vec!["provider-tui"],
            "Напиши один короткий абзац о будущем искусственного интеллекта.",
            Duration::from_secs(120),
        ),
        (
            vec!["provider-tui", "-p", "short prompt", "-t", "2.5"],
            "short prompt",
            Duration::from_millis(2500),
        ),
    ] {
        let options = Cli::try_parse_from(args).unwrap().options();
        assert!(options.filters.is_empty());
        assert_eq!(options.prompt, prompt);
        assert_eq!(options.max_tokens, 128);
        assert_eq!(options.concurrency, 3);
        assert_eq!(options.timeout, timeout);
    }
}

#[test]
fn bare_models_flag_means_no_filters() {
    let cli = Cli::try_parse_from(["provider-tui", "--models"]).unwrap();
    assert!(cli.options().filters.is_empty());
}

#[test]
fn invalid_numeric_options_are_rejected() {
    for args in [
        vec!["provider-tui", "--concurrency", "-1"],
        vec!["provider-tui", "--max-tokens", "0"],
        vec!["provider-tui", "--timeout", "0"],
        vec!["provider-tui", "--timeout", "-1"],
        vec!["provider-tui", "--timeout", "NaN"],
        vec!["provider-tui", "--timeout", "inf"],
    ] {
        assert!(Cli::try_parse_from(args).is_err());
    }
}

#[test]
fn provider_flag_requires_a_complete_pair() {
    assert!(
        Cli::try_parse_from(["provider-tui", "--provider", "https://one.example/v1",]).is_err()
    );
}

#[test]
fn explicit_credentials_are_the_fallback() {
    let cli = cli_with_missing_store(
        "fallback",
        &[
            "--base-url",
            "https://api.fallback.example/v1",
            "--api-key",
            "test-only-key",
        ],
    );
    assert_provider_fields(
        &cli,
        &[(
            "fallback",
            "https://api.fallback.example/v1",
            "test-only-key",
        )],
    );
}

#[test]
fn file_entries_precede_pairs_and_ignore_fallback_credentials() {
    let config = missing_store("combined");
    fs::write(
        &config,
        "[{\"name\":\"file\",\"base_url\":\"https://file.example/v1\",\"api_key\":\"file-key\"}]",
    )
    .unwrap();
    let cli = Cli::try_parse_from([
        "provider-tui",
        "--providers-file",
        config.to_str().unwrap(),
        "--provider",
        "https://pair.example/v1",
        "pair-key",
        "--base-url",
        "https://ignored.example/v1",
        "--api-key",
        "ignored-key",
    ])
    .unwrap();
    let providers = resolve_providers(&cli).unwrap();
    fs::remove_file(config).unwrap();
    assert_eq!(providers.len(), 2);
    assert_eq!(providers[0].name, "file");
    assert_eq!(providers[1].name, "pair");
    assert!(
        providers
            .iter()
            .all(|provider| provider.api_key != "ignored-key")
    );
}

#[test]
fn missing_fallback_credentials_are_validation_errors() {
    let config = missing_store("missing-credentials");
    for extra in [
        vec!["--base-url", "https://api.example.com/v1"],
        vec!["--api-key", "test-only-key"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_provider-tui"))
            .env_remove("PROVIDER_API_KEY")
            .args(["--config", config.to_str().unwrap()])
            .args(extra)
            .output()
            .unwrap();
        assert!(!output.status.success());
    }
}

#[test]
fn environment_compatibility_runs_in_isolation() {
    let env_store = missing_store("environment-store");
    let explicit_store = missing_store("explicit-store");
    fs::write(
        &env_store,
        r#"[{"name":"from-env","base_url":"https://env.example/v1","api_key":"env-file-key"}]"#,
    )
    .unwrap();
    fs::write(
        &explicit_store,
        r#"[{"name":"from-explicit","base_url":"https://explicit.example/v1","api_key":"explicit-file-key"}]"#,
    )
    .unwrap();
    let direct_store = missing_store("environment-direct");
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "environment_compatibility_helper", "--nocapture"])
        .env("PROVIDER_TUI_TEST_ENV_HELPER", "1")
        .env("PROVIDER_TUI_CONFIG", &env_store)
        .env("PROVIDER_API_KEY", "env-key")
        .env("PROVIDER_TUI_TEST_EXPLICIT_STORE", &explicit_store)
        .env("PROVIDER_TUI_TEST_DIRECT_STORE", &direct_store)
        .output()
        .unwrap();
    fs::remove_file(env_store).unwrap();
    fs::remove_file(explicit_store).unwrap();
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn environment_compatibility_helper() {
    if std::env::var_os("PROVIDER_TUI_TEST_ENV_HELPER").is_none() {
        return;
    }

    let cli = Cli::try_parse_from(["provider-tui"]).unwrap();
    let providers = resolve_providers(&cli).unwrap();
    assert_eq!(providers[0].name, "from-env");

    let explicit = std::env::var("PROVIDER_TUI_TEST_EXPLICIT_STORE").unwrap();
    let cli = Cli::try_parse_from(["provider-tui", "--config", &explicit]).unwrap();
    let providers = resolve_providers(&cli).unwrap();
    assert_eq!(providers[0].name, "from-explicit");

    for (args, name, api_key) in [
        (
            vec![
                "--provider",
                "https://pair-only.example/v1",
                "pair-only-key",
            ],
            "pair-only",
            "pair-only-key",
        ),
        (
            vec![
                "--base-url",
                "https://api.direct-only.example/v1",
                "--api-key",
                "direct-only-key",
            ],
            "direct-only",
            "direct-only-key",
        ),
    ] {
        let mut argv = vec!["provider-tui"];
        argv.extend(args);
        let cli = Cli::try_parse_from(argv).unwrap();
        let providers = resolve_providers(&cli).unwrap();
        assert_eq!(providers.len(), 1);
        assert_eq!(providers[0].name, name);
        assert_eq!(providers[0].api_key, api_key);
    }

    let direct = std::env::var("PROVIDER_TUI_TEST_DIRECT_STORE").unwrap();
    let cli = Cli::try_parse_from([
        "provider-tui",
        "--config",
        &direct,
        "--base-url",
        "https://api.environment.example/v1",
    ])
    .unwrap();
    let providers = resolve_providers(&cli).unwrap();
    assert_eq!(providers[0].api_key, "env-key");

    let cli = Cli::try_parse_from([
        "provider-tui",
        "--config",
        &direct,
        "--base-url",
        "https://api.environment.example/v1",
        "--api-key",
        "explicit-key",
    ])
    .unwrap();
    let providers = resolve_providers(&cli).unwrap();
    assert_eq!(providers[0].api_key, "explicit-key");
}

#[test]
fn into_app_constructs_the_selected_provider_state() {
    let config = missing_store("into-app");
    let cli = Cli::try_parse_from([
        "provider-tui",
        "--config",
        config.to_str().unwrap(),
        "--provider",
        "https://api.startup.example/v1",
        "test-only-key",
    ])
    .unwrap();
    let app = into_app(cli).unwrap();
    assert_eq!(
        app.providers,
        vec![Provider {
            name: "startup".into(),
            base_url: "https://api.startup.example/v1".into(),
            api_key: "test-only-key".into(),
        }]
    );
}

#[test]
fn masked_keys_cover_ascii_length_boundary_and_non_ascii_input() {
    for api_key in ["12345678901234", "12345678901234é"] {
        let provider = Provider {
            name: "test".into(),
            base_url: "https://example.com/v1".into(),
            api_key: api_key.into(),
        };
        assert_eq!(provider.masked_key(), "***");
    }
}

#[test]
fn binary_help_exposes_the_real_cli() {
    let output = Command::new(env!("CARGO_BIN_EXE_provider-tui"))
        .env_remove("PROVIDER_TUI_CONFIG")
        .arg("--help")
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Usage:"));
    assert!(stdout.contains("--provider <BASE_URL> <API_KEY>"));
    assert!(stdout.contains("--providers-file"));
    assert!(stdout.contains("-p, --prompt"));
    assert!(stdout.contains("-t, --timeout"));
    let default_config = dirs::home_dir().unwrap().join(".provider_tui.json");
    assert!(stdout.contains(default_config.to_str().unwrap()));
}

#[test]
fn binary_startup_errors_before_fullscreen_initialization() {
    let config = missing_store("binary-startup-error");
    let output = Command::new(env!("CARGO_BIN_EXE_provider-tui"))
        .env_remove("PROVIDER_API_KEY")
        .args([
            "--config",
            config.to_str().unwrap(),
            "--base-url",
            "https://api.startup.example/v1",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.contains("no providers configured"),
        "stderr: {stderr}"
    );
    assert!(!stdout.contains("\u{1b}[?1049h"));
    assert!(!stderr.contains("\u{1b}[?1049h"));
}
