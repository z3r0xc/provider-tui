use crate::{
    app::{App, RunOptions},
    config::{ConfigError, Provider, load_store, provider_name},
};
use clap::{ArgAction, Parser};
use std::{
    collections::{HashMap, HashSet},
    env,
    path::PathBuf,
    time::Duration,
};

#[derive(Clone, Debug, Parser)]
#[command(name = "provider-tui", version, about)]
pub struct Cli {
    /// Provider JSON store.
    #[arg(
        long,
        visible_alias = "providers-file",
        help = config_help()
    )]
    config: Option<PathBuf>,

    /// Add a provider as BASE_URL API_KEY; repeat for multiple providers.
    #[arg(
        long = "provider",
        value_names = ["BASE_URL", "API_KEY"],
        num_args = 2,
        action = ArgAction::Append
    )]
    providers: Vec<String>,

    /// Fallback base URL when the store and --provider supply no entries.
    #[arg(long)]
    base_url: Option<String>,

    /// Fallback API key when the store and --provider supply no entries.
    #[arg(long)]
    api_key: Option<String>,

    /// Only check models matching at least one filter.
    #[arg(long, num_args = 0..)]
    models: Vec<String>,

    /// Prompt sent for each model check.
    #[arg(
        short = 'p',
        long,
        default_value = "Напиши один короткий абзац о будущем искусственного интеллекта."
    )]
    prompt: String,

    /// Maximum completion tokens per check.
    #[arg(long, default_value = "128", value_parser = parse_positive::<u32>)]
    max_tokens: u32,

    /// Maximum number of concurrent model checks.
    #[arg(short = 'c', long, default_value = "3", value_parser = parse_positive::<usize>)]
    concurrency: usize,

    /// Per-request timeout in seconds.
    #[arg(short = 't', long, default_value = "120", value_parser = parse_timeout)]
    timeout: f64,
}

impl Cli {
    pub fn options(&self) -> RunOptions {
        RunOptions {
            filters: self.models.clone(),
            prompt: self.prompt.clone(),
            max_tokens: self.max_tokens,
            concurrency: self.concurrency,
            timeout: Duration::from_secs_f64(self.timeout),
        }
    }

    fn config_path(&self) -> PathBuf {
        self.config
            .clone()
            .map(expand_home)
            .unwrap_or_else(default_config_path)
    }
}

pub fn resolve_providers(cli: &Cli) -> Result<Vec<Provider>, ConfigError> {
    let mut providers = load_configured_store(cli)?;
    for pair in cli.providers.chunks_exact(2) {
        let provider = Provider {
            name: provider_name(&pair[0]),
            base_url: pair[0].clone(),
            api_key: pair[1].clone(),
        };
        provider.validate()?;
        providers.push(provider);
    }

    if providers.is_empty()
        && let Some(provider) = direct_provider(cli)?
    {
        providers.push(provider);
    }

    let mut used = HashSet::new();
    let mut next_suffixes = HashMap::new();
    for provider in &mut providers {
        let base = provider.name.clone();
        if used.insert(base.clone()) {
            next_suffixes.insert(base, 2);
            continue;
        }
        let next = next_suffixes.entry(base.clone()).or_insert(2);
        loop {
            let candidate = format!("{base}-{next}");
            *next += 1;
            if used.insert(candidate.clone()) {
                provider.name = candidate;
                break;
            }
        }
    }
    Ok(providers)
}

fn load_configured_store(cli: &Cli) -> Result<Vec<Provider>, ConfigError> {
    if cli.config.is_none() && has_explicit_providers(cli) {
        return Ok(Vec::new());
    }
    load_store(&cli.config_path())
}

fn has_explicit_providers(cli: &Cli) -> bool {
    !cli.providers.is_empty() || cli.base_url.is_some() || cli.api_key.is_some()
}

fn direct_provider(cli: &Cli) -> Result<Option<Provider>, ConfigError> {
    if !has_explicit_providers(cli) {
        return Ok(None);
    }
    let api_key = cli
        .api_key
        .clone()
        .or_else(|| env::var("PROVIDER_API_KEY").ok());
    let (Some(base_url), Some(api_key)) = (&cli.base_url, api_key) else {
        return Err(ConfigError::Invalid(
            "no providers configured; supply --provider or both --base-url and --api-key".into(),
        ));
    };
    let provider = Provider {
        name: provider_name(base_url),
        base_url: base_url.clone(),
        api_key,
    };
    provider.validate()?;
    Ok(Some(provider))
}

pub fn into_app(cli: Cli) -> Result<App, ConfigError> {
    let options = cli.options();
    let providers = resolve_providers(&cli)?;
    Ok(App::new(providers, cli.config_path(), options))
}

fn config_help() -> String {
    format!(
        "Provider JSON store [default: {}]",
        default_config_path().display()
    )
}

fn default_config_path() -> PathBuf {
    let path = env::var_os("PROVIDER_TUI_CONFIG")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("~/.provider_tui.json"));
    expand_home(path)
}

fn expand_home(path: PathBuf) -> PathBuf {
    let Ok(remainder) = path.strip_prefix("~") else {
        return path;
    };
    match dirs::home_dir() {
        Some(home) => home.join(remainder),
        None => path,
    }
}

fn parse_positive<T>(value: &str) -> Result<T, String>
where
    T: std::str::FromStr + PartialEq + Default,
{
    let parsed = value
        .parse()
        .map_err(|_| "value must be a positive integer".to_owned())?;
    if parsed == T::default() {
        return Err("value must be greater than zero".into());
    }
    Ok(parsed)
}

fn parse_timeout(value: &str) -> Result<f64, String> {
    let seconds: f64 = value
        .parse()
        .map_err(|_| "timeout must be a number".to_owned())?;
    if !seconds.is_finite() || seconds <= 0.0 {
        return Err("timeout must be finite and greater than zero".into());
    }
    Duration::try_from_secs_f64(seconds).map_err(|_| "timeout is too large".to_owned())?;
    Ok(seconds)
}
