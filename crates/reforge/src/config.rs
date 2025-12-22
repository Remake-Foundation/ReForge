//! Configuration loading from forge.toml and environment variables.

use serde::Deserialize;
use std::path::Path;

/// Default Forge configuration
#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    #[serde(default = "default_host")]
    pub host: String,
    
    #[serde(default = "default_port")]
    pub port: u16,
    
    #[serde(default = "default_env")]
    pub env: Environment,
    
    #[serde(default)]
    pub database_url: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            host: default_host(),
            port: default_port(),
            env: default_env(),
            database_url: None,
        }
    }
}

fn default_host() -> String {
    "127.0.0.1".to_string()
}

fn default_port() -> u16 {
    3000
}

fn default_env() -> Environment {
    Environment::Development
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Environment {
    #[default]
    Development,
    Production,
    Test,
}

impl Environment {
    pub fn is_dev(&self) -> bool {
        matches!(self, Environment::Development)
    }

    pub fn is_prod(&self) -> bool {
        matches!(self, Environment::Production)
    }
}

impl Config {
    /// Load configuration from forge.toml file
    pub fn from_file(path: impl AsRef<Path>) -> crate::Result<Self> {
        let content = std::fs::read_to_string(path.as_ref()).map_err(|e| {
            crate::AppError::internal(format!("Failed to read config file: {}", e))
        })?;
        
        let config: Config = toml::from_str(&content).map_err(|e| {
            crate::AppError::internal(format!("Failed to parse config file: {}", e))
        })?;
        
        Ok(config)
    }

    /// Load configuration from reforge.toml with environment variable overrides
    pub fn load() -> crate::Result<Self> {
        // Load .env file if present
        let _ = dotenvy::dotenv();

        // Try to load reforge.toml, fallback to defaults
        let mut config = if Path::new("reforge.toml").exists() {
            Self::from_file("reforge.toml")?
        } else {
            Self::default()
        };

        // Override with environment variables
        if let Ok(host) = std::env::var("REFORGE_HOST") {
            config.host = host;
        }
        if let Ok(port) = std::env::var("REFORGE_PORT") {
            config.port = port.parse().unwrap_or(default_port());
        }
        if let Ok(env) = std::env::var("REFORGE_ENV") {
            config.env = match env.to_lowercase().as_str() {
                "production" | "prod" => Environment::Production,
                "test" => Environment::Test,
                _ => Environment::Development,
            };
        }
        if let Ok(db_url) = std::env::var("DATABASE_URL") {
            config.database_url = Some(db_url);
        }

        Ok(config)
    }

    /// Get the bind address as a string
    pub fn bind_addr(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}
