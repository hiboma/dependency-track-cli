use anyhow::{Context, Result};
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Clone)]
pub enum AuthMethod {
    ApiKey(String),
    BearerToken(String),
}

impl std::fmt::Debug for AuthMethod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AuthMethod::ApiKey(_) => write!(f, "ApiKey([REDACTED])"),
            AuthMethod::BearerToken(_) => write!(f, "BearerToken([REDACTED])"),
        }
    }
}

#[derive(Clone)]
pub struct Config {
    pub base_url: String,
    pub auth: AuthMethod,
}

impl std::fmt::Debug for Config {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Config")
            .field("base_url", &self.base_url)
            .field("auth", &self.auth)
            .finish()
    }
}

#[derive(Debug, Deserialize, Default)]
struct FileConfig {
    base_url: Option<String>,
    api_key: Option<String>,
}

impl Config {
    /// Load config with priority: CLI args > env vars > config file
    /// Auth priority: --api-key/DT_API_KEY > DT_TOKEN
    pub fn load(cli_base_url: Option<&str>, cli_api_key: Option<&str>) -> Result<Self> {
        let file_config = Self::load_file().unwrap_or_default();

        let base_url = cli_base_url
            .map(String::from)
            .or_else(|| std::env::var("DT_BASE_URL").ok())
            .or(file_config.base_url)
            .context(
                "base_url is required. Set DT_BASE_URL env var, --base-url flag, or config file.",
            )?;

        let base_url = base_url.trim_end_matches('/').to_string();

        let auth = if let Some(key) = cli_api_key
            .map(String::from)
            .or_else(|| std::env::var("DT_API_KEY").ok())
            .or(file_config.api_key)
        {
            AuthMethod::ApiKey(key)
        } else if let Ok(token) = std::env::var("DT_TOKEN") {
            AuthMethod::BearerToken(token)
        } else {
            anyhow::bail!(
                "Authentication required. Set DT_API_KEY, DT_TOKEN env var, --api-key flag, or config file."
            );
        };

        Ok(Config { base_url, auth })
    }

    /// Load only base_url (for login command which doesn't need auth)
    pub fn load_base_url_only(cli_base_url: Option<&str>) -> Result<String> {
        let file_config = Self::load_file().unwrap_or_default();

        let base_url = cli_base_url
            .map(String::from)
            .or_else(|| std::env::var("DT_BASE_URL").ok())
            .or(file_config.base_url)
            .context(
                "base_url is required. Set DT_BASE_URL env var, --base-url flag, or config file.",
            )?;

        Ok(base_url.trim_end_matches('/').to_string())
    }

    fn config_path() -> Option<PathBuf> {
        // XDG_CONFIG_HOME > ~/.config (cross-platform consistent)
        let config_dir = std::env::var("XDG_CONFIG_HOME")
            .ok()
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                dirs::home_dir()
                    .unwrap_or_else(|| PathBuf::from("."))
                    .join(".config")
            });
        Some(config_dir.join("dependency-track-cli").join("config.toml"))
    }

    fn load_file() -> Option<FileConfig> {
        let path = Self::config_path()?;
        let content = std::fs::read_to_string(path).ok()?;
        toml::from_str(&content).ok()
    }
}
