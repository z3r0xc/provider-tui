use crate::{
    config::{ConfigError, expand_home},
    run::RunOptions,
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedOptions {
    pub filters: Vec<String>,
    pub prompt: String,
    pub max_tokens: u32,
    pub concurrency: usize,
    pub timeout_secs: f64,
}

impl Default for SavedOptions {
    fn default() -> Self {
        Self::from_options(&RunOptions::default())
    }
}

impl SavedOptions {
    pub fn from_options(options: &RunOptions) -> Self {
        Self {
            filters: options.filters.clone(),
            prompt: options.prompt.clone(),
            max_tokens: options.max_tokens,
            concurrency: options.concurrency,
            timeout_secs: options.timeout.as_secs_f64(),
        }
    }

    pub fn to_options(&self) -> Result<RunOptions, ConfigError> {
        if self.concurrency == 0 {
            return Err(ConfigError::Invalid(
                "concurrency должна быть больше нуля".into(),
            ));
        }
        if self.max_tokens == 0 {
            return Err(ConfigError::Invalid(
                "max_tokens должен быть больше нуля".into(),
            ));
        }
        if !self.timeout_secs.is_finite() || self.timeout_secs <= 0.0 {
            return Err(ConfigError::Invalid(
                "таймаут должен быть конечным положительным числом".into(),
            ));
        }
        let timeout = Duration::try_from_secs_f64(self.timeout_secs)
            .map_err(|_| ConfigError::Invalid("таймаут вне допустимого диапазона".into()))?;
        Ok(RunOptions {
            filters: self.filters.clone(),
            prompt: self.prompt.clone(),
            max_tokens: self.max_tokens,
            concurrency: self.concurrency,
            timeout,
        })
    }
}

pub fn default_settings_path() -> PathBuf {
    std::env::var_os("PROVIDER_TUI_SETTINGS")
        .map(PathBuf::from)
        .unwrap_or_else(|| expand_home(PathBuf::from("~/.provider_tui_settings.json")))
}

pub fn load_settings(path: &Path) -> Result<Option<SavedOptions>, ConfigError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    Ok(Some(serde_json::from_str(&text)?))
}

pub fn save_settings(path: &Path, options: &SavedOptions) -> Result<(), ConfigError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let body = serde_json::to_string_pretty(options)? + "\n";
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".tmp");
    let temporary = PathBuf::from(temporary);
    fs::write(&temporary, body)?;
    fs::rename(temporary, path)?;
    Ok(())
}
