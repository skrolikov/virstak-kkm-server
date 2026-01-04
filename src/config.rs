use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::env;
use std::fs;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub logging: LoggingConfig,
    pub security: SecurityConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub command_timeout: u32, // seconds
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    pub level: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityConfig {
    #[serde(skip_serializing, skip_deserializing, default = "default_jwt_secret")]
    pub jwt_secret: String,
    #[serde(default = "default_jwt_expiration")]
    pub jwt_expiration_hours: u64,
}

fn default_jwt_secret() -> String {
    "change-this-in-production".to_string()
}

fn default_jwt_expiration() -> u64 {
    24
}

impl Default for Config {
    fn default() -> Self {
        Self {
            server: ServerConfig {
                host: "127.0.0.1".to_string(),
                port: 8080,
                command_timeout: 30,
            },
            database: DatabaseConfig {
                url: "sqlite://data/database.db".to_string(),
            },
            logging: LoggingConfig {
                level: "info".to_string(),
            },
            security: SecurityConfig {
                jwt_secret: "change-this-in-production".to_string(),
                jwt_expiration_hours: 24,
            },
        }
    }
}

impl Config {
    pub fn load() -> Result<Self> {
        // Load .env file if exists
        let _ = dotenv::dotenv();

        // Try to load from file, otherwise use defaults
        let mut config = match fs::read_to_string("config/settings.json") {
            Ok(contents) => serde_json::from_str(&contents)?,
            Err(_) => {
                let config = Config::default();
                config.save()?;
                config
            }
        };

        // Override with environment variables if set
        if let Ok(host) = env::var("SERVER_HOST") {
            config.server.host = host;
        }
        if let Ok(port) = env::var("SERVER_PORT") {
            config.server.port = port.parse().unwrap_or(8080);
        }
        if let Ok(timeout) = env::var("COMMAND_TIMEOUT") {
            config.server.command_timeout = timeout.parse().unwrap_or(30);
        }
        if let Ok(db_url) = env::var("DATABASE_URL") {
            config.database.url = db_url;
        }
        if let Ok(log_level) = env::var("LOG_LEVEL") {
            config.logging.level = log_level;
        }
        if let Ok(jwt_secret) = env::var("JWT_SECRET") {
            config.security.jwt_secret = jwt_secret;
        }
        if let Ok(jwt_exp) = env::var("JWT_EXPIRATION_HOURS") {
            config.security.jwt_expiration_hours = jwt_exp.parse().unwrap_or(24);
        }

        Ok(config)
    }

    pub fn save(&self) -> Result<()> {
        // Create config directory if not exists
        fs::create_dir_all("config")?;
        
        let contents = serde_json::to_string_pretty(self)?;
        fs::write("config/settings.json", contents)?;
        Ok(())
    }
}
