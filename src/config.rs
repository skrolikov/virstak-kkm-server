use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::PathBuf;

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
        // Default database path in ProgramData (for services) or APPDATA (for user mode)
        let db_url = if let Ok(program_data) = env::var("ProgramData") {
            // Use ProgramData for Windows services
            let db_path = PathBuf::from(program_data).join("OpenKKMServer").join("data.db");
            format!("sqlite://{}", db_path.to_string_lossy())
        } else if let Ok(appdata) = env::var("APPDATA") {
            // Fallback to APPDATA for user mode
            let db_path = PathBuf::from(appdata).join("OpenKKMServer").join("data.db");
            format!("sqlite://{}", db_path.to_string_lossy())
        } else {
            "sqlite://data/data.db".to_string()
        };

        Self {
            server: ServerConfig {
                host: "127.0.0.1".to_string(),
                port: 8080,
                command_timeout: 30,
            },
            database: DatabaseConfig {
                url: db_url,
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

        // Try to load from file, check multiple locations
        let mut config = None;

        // Try ProgramData directory first (for services)
        if let Ok(program_data) = env::var("ProgramData") {
            let settings_path = PathBuf::from(program_data).join("OpenKKMServer").join("settings.json");
            if let Ok(contents) = fs::read_to_string(settings_path) {
                config = Some(serde_json::from_str(&contents)?);
            }
        }

        // Try APPDATA directory (for user mode)
        if config.is_none() {
            if let Ok(appdata) = env::var("APPDATA") {
                let settings_path = PathBuf::from(appdata).join("OpenKKMServer").join("settings.json");
                if let Ok(contents) = fs::read_to_string(settings_path) {
                    config = Some(serde_json::from_str(&contents)?);
                }
            }
        }

        // Try current directory (for portable/development version)
        if config.is_none() {
            if let Ok(contents) = fs::read_to_string("settings.json") {
                config = Some(serde_json::from_str(&contents)?);
            }
        }

        // Try config directory (for development)
        if config.is_none() {
            if let Ok(contents) = fs::read_to_string("config/settings.json") {
                config = Some(serde_json::from_str(&contents)?);
            }
        }

        let mut config = match config {
            Some(config) => config,
            None => {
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
        let contents = serde_json::to_string_pretty(self)?;

        // Try to save to ProgramData directory first (for services)
        if let Ok(program_data) = env::var("ProgramData") {
            let config_dir = PathBuf::from(program_data).join("OpenKKMServer");
            fs::create_dir_all(&config_dir)?;
            let settings_path = config_dir.join("settings.json");
            if fs::write(settings_path, &contents).is_ok() {
                return Ok(());
            }
        }

        // Fallback to APPDATA directory (for user mode)
        if let Ok(appdata) = env::var("APPDATA") {
            let config_dir = PathBuf::from(appdata).join("OpenKKMServer");
            fs::create_dir_all(&config_dir)?;
            let settings_path = config_dir.join("settings.json");
            if fs::write(settings_path, &contents).is_ok() {
                return Ok(());
            }
        }

        // Fallback to current directory (for portable/development version)
        if fs::write("settings.json", &contents).is_ok() {
            return Ok(());
        }

        // Fallback to config directory (for development)
        fs::create_dir_all("config")?;
        fs::write("config/settings.json", contents)?;
        Ok(())
    }
}
