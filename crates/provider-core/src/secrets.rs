use crate::config::{ConfigError, Provider, read_providers, save_store, write_providers};
use std::{
    collections::HashMap,
    fmt,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

pub const KEYRING_SERVICE: &str = "provider-tui";

#[derive(Debug)]
pub struct SecretError(pub String);

impl fmt::Display for SecretError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for SecretError {}

pub trait SecretStore: Send + Sync {
    fn get(&self, account: &str) -> Result<Option<String>, SecretError>;
    fn set(&self, account: &str, secret: &str) -> Result<(), SecretError>;
    fn delete(&self, account: &str) -> Result<(), SecretError>;
}

pub struct KeyringStore;

impl SecretStore for KeyringStore {
    fn get(&self, account: &str) -> Result<Option<String>, SecretError> {
        let entry =
            keyring::v1::Entry::new(KEYRING_SERVICE, account).map_err(map_keyring_error)?;
        match entry.get_password() {
            Ok(secret) => Ok(Some(secret)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(error) => Err(map_keyring_error(error)),
        }
    }

    fn set(&self, account: &str, secret: &str) -> Result<(), SecretError> {
        let entry =
            keyring::v1::Entry::new(KEYRING_SERVICE, account).map_err(map_keyring_error)?;
        entry.set_password(secret).map_err(map_keyring_error)
    }

    fn delete(&self, account: &str) -> Result<(), SecretError> {
        let entry =
            keyring::v1::Entry::new(KEYRING_SERVICE, account).map_err(map_keyring_error)?;
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(error) => Err(map_keyring_error(error)),
        }
    }
}

fn map_keyring_error(error: keyring::Error) -> SecretError {
    SecretError(error.to_string())
}

#[derive(Clone, Default)]
pub struct MemorySecrets {
    entries: Arc<Mutex<HashMap<String, String>>>,
}

impl SecretStore for MemorySecrets {
    fn get(&self, account: &str) -> Result<Option<String>, SecretError> {
        Ok(self.entries.lock().unwrap().get(account).cloned())
    }

    fn set(&self, account: &str, secret: &str) -> Result<(), SecretError> {
        self.entries
            .lock()
            .unwrap()
            .insert(account.into(), secret.into());
        Ok(())
    }

    fn delete(&self, account: &str) -> Result<(), SecretError> {
        self.entries.lock().unwrap().remove(account);
        Ok(())
    }
}

pub struct ProviderStore {
    path: PathBuf,
    secrets: Option<Box<dyn SecretStore>>,
}

impl ProviderStore {
    pub fn plaintext(path: PathBuf) -> Self {
        Self {
            path,
            secrets: None,
        }
    }

    pub fn keyring(path: PathBuf) -> Self {
        Self::with_secrets(path, KeyringStore)
    }

    pub fn with_secrets(path: PathBuf, secrets: impl SecretStore + 'static) -> Self {
        Self {
            path,
            secrets: Some(Box::new(secrets)),
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn load(&self) -> Result<Vec<Provider>, ConfigError> {
        let mut providers = read_providers(&self.path)?;
        if let Some(secrets) = &self.secrets {
            for provider in &mut providers {
                if provider.api_key.is_empty() {
                    match secrets.get(&provider.name) {
                        Ok(secret) => provider.api_key = secret.unwrap_or_default(),
                        Err(error) => return Err(secret_unavailable(error)),
                    }
                }
            }
        }
        for provider in &providers {
            provider.validate()?;
        }
        Ok(providers)
    }

    pub fn save(&self, providers: &[Provider]) -> Result<(), ConfigError> {
        for provider in providers {
            provider.validate()?;
        }
        let Some(secrets) = &self.secrets else {
            return save_store(&self.path, providers);
        };
        let previous = read_providers(&self.path).unwrap_or_default();
        for provider in providers {
            if secrets.set(&provider.name, &provider.api_key).is_err() {
                return save_store(&self.path, providers);
            }
        }
        for stale in &previous {
            let still_present = providers.iter().any(|item| item.name == stale.name);
            if !still_present {
                secrets.delete(&stale.name).map_err(secret_unavailable)?;
            }
        }
        let cleared: Vec<Provider> = providers
            .iter()
            .map(|provider| Provider {
                api_key: String::new(),
                ..provider.clone()
            })
            .collect();
        write_providers(&self.path, &cleared)
    }

    pub fn migrate(&self) -> Result<usize, ConfigError> {
        let Some(secrets) = &self.secrets else {
            return Ok(0);
        };
        let mut providers = read_providers(&self.path)?;
        let mut migrated = 0;
        for provider in &mut providers {
            if provider.api_key.is_empty() {
                continue;
            }
            secrets
                .set(&provider.name, &provider.api_key)
                .map_err(secret_unavailable)?;
            provider.api_key.clear();
            migrated += 1;
        }
        if migrated > 0 {
            write_providers(&self.path, &providers)?;
        }
        Ok(migrated)
    }

    pub fn delete_secret(&self, account: &str) -> Result<(), SecretError> {
        match &self.secrets {
            Some(secrets) => secrets.delete(account),
            None => Ok(()),
        }
    }
}

fn secret_unavailable(error: SecretError) -> ConfigError {
    ConfigError::Invalid(format!("хранилище ключей недоступно: {error}"))
}
