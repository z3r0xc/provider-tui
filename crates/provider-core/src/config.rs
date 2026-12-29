use reqwest::Url;
use serde::{Deserialize, Serialize};
use std::{
    fmt, io,
    path::PathBuf,
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provider {
    #[serde(default)]
    pub name: String,
    pub base_url: String,
    pub api_key: String,
}

impl Provider {
    pub fn masked_key(&self) -> String {
        if !self.api_key.is_ascii() || self.api_key.len() <= 14 {
            return "***".into();
        }
        format!(
            "{}…{}",
            &self.api_key[..8],
            &self.api_key[self.api_key.len() - 4..]
        )
    }

    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.name.trim().is_empty() || self.api_key.trim().is_empty() {
            return Err(ConfigError::Invalid(
                "имя и API-ключ не должны быть пустыми".into(),
            ));
        }
        if self.api_key.chars().any(char::is_whitespace) {
            return Err(ConfigError::Invalid(
                "API-ключ не должен содержать пробелы".into(),
            ));
        }
        validate_base_url(&self.base_url)
    }

    pub fn endpoint(&self, suffix: &str) -> Result<Url, ConfigError> {
        self.validate()?;
        let mut url = Url::parse(self.base_url.trim())
            .map_err(|_| ConfigError::Invalid("некорректный base URL".into()))?;
        let path = format!(
            "{}/{}",
            url.path().trim_end_matches('/'),
            suffix.trim_start_matches('/')
        );
        url.set_path(&path);
        Ok(url)
    }
}

fn validate_base_url(base_url: &str) -> Result<(), ConfigError> {
    let url = Url::parse(base_url.trim())
        .map_err(|_| ConfigError::Invalid("некорректный base URL".into()))?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(ConfigError::Invalid(
            "base URL должен быть HTTP(S) адресом с путём, без userinfo, query и fragment".into(),
        ));
    }
    Ok(())
}

#[derive(Debug)]
pub enum ConfigError {
    Io(io::Error),
    Json(serde_json::Error),
    Invalid(String),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "ошибка ввода-вывода конфигурации: {error}"),
            Self::Json(error) => write!(f, "некорректный JSON конфигурации: {error}"),
            Self::Invalid(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for ConfigError {}
impl From<io::Error> for ConfigError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}
impl From<serde_json::Error> for ConfigError {
    fn from(value: serde_json::Error) -> Self {
        Self::Json(value)
    }
}

pub fn provider_name(base_url: &str) -> String {
    let parsed = Url::parse(base_url).ok();
    let host = parsed.as_ref().and_then(Url::host_str).unwrap_or(base_url);
    let host = host.trim_matches(['[', ']']);
    let host = host.strip_prefix("api.").unwrap_or(host);
    let name = if host.parse::<std::net::IpAddr>().is_ok() || host == "localhost" {
        host
    } else {
        host.split('.').next().unwrap_or(host)
    };
    if name.is_empty() {
        "provider".into()
    } else {
        name.into()
    }
}

pub fn expand_home(path: PathBuf) -> PathBuf {
    let Ok(remainder) = path.strip_prefix("~") else {
        return path;
    };
    match dirs::home_dir() {
        Some(home) => home.join(remainder),
        None => path,
    }
}

