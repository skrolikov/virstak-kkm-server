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
    #[serde(default)]
    pub virstak: VirstakConfig,
}

/// Link from this cash-register PC to one company location in VIRSTAK.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VirstakConfig {
    #[serde(default)]
    pub enabled: bool,
    /// Base URL of virstak-core, for example https://api.example.com
    #[serde(default)]
    pub core_url: String,
    #[serde(default)]
    pub location_id: String,
    /// Pairing token issued for this location. Stored locally, sent only as the agent credential.
    #[serde(default)]
    pub agent_token: String,
    #[serde(default = "default_agent_name")]
    pub agent_name: String,
}

fn default_agent_name() -> String {
    "VIRSTAK KKM".to_string()
}

impl Default for VirstakConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            core_url: String::new(),
            location_id: String::new(),
            agent_token: String::new(),
            agent_name: default_agent_name(),
        }
    }
}

impl VirstakConfig {
    pub fn is_linked(&self) -> bool {
        self.enabled
            && !self.core_url.trim().is_empty()
            && !self.location_id.trim().is_empty()
            && !self.agent_token.trim().is_empty()
    }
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
        let db_url = if let Ok(program_data) = env::var("ProgramData") {
            let db_path = PathBuf::from(program_data).join("OpenKKMServer").join("data.db");
            format!("sqlite://{}", db_path.to_string_lossy())
        } else if let Ok(appdata) = env::var("APPDATA") {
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
            virstak: VirstakConfig::default(),
        }
    }
}

impl Config {
    pub fn load() -> Result<Self> {
        let _ = dotenv::dotenv();

        let mut config = None;

        if let Ok(program_data) = env::var("ProgramData") {
            let settings_path = PathBuf::from(program_data).join("OpenKKMServer").join("settings.json");
            if let Ok(contents) = fs::read_to_string(settings_path) {
                config = Some(serde_json::from_str(&contents)?);
            }
        }

        if config.is_none() {
            if let Ok(appdata) = env::var("APPDATA") {
                let settings_path = PathBuf::from(appdata).join("OpenKKMServer").join("settings.json");
                if let Ok(contents) = fs::read_to_string(settings_path) {
                    config = Some(serde_json::from_str(&contents)?);
                }
            }
        }

        if config.is_none() {
            if let Ok(contents) = fs::read_to_string("settings.json") {
                config = Some(serde_json::from_str(&contents)?);
            }
        }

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
        if let Ok(enabled) = env::var("VIRSTAK_KKM_ENABLED") {
            config.virstak.enabled = matches!(enabled.to_ascii_lowercase().as_str(), "1" | "true" | "yes");
        }
        if let Ok(core_url) = env::var("VIRSTAK_CORE_URL") {
            config.virstak.core_url = core_url;
        }
        if let Ok(location_id) = env::var("VIRSTAK_LOCATION_ID") {
            config.virstak.location_id = location_id;
        }
        if let Ok(agent_token) = env::var("VIRSTAK_AGENT_TOKEN") {
            config.virstak.agent_token = agent_token;
        }
        if let Ok(agent_name) = env::var("VIRSTAK_AGENT_NAME") {
            config.virstak.agent_name = agent_name;
        }

        Ok(config)
    }

    pub fn save(&self) -> Result<()> {
        let contents = serde_json::to_string_pretty(self)?;

        if let Ok(program_data) = env::var("ProgramData") {
            let config_dir = PathBuf::from(program_data).join("OpenKKMServer");
            fs::create_dir_all(&config_dir)?;
            let settings_path = config_dir.join("settings.json");
            if fs::write(settings_path, &contents).is_ok() {
                return Ok(());
            }
        }

        if let Ok(appdata) = env::var("APPDATA") {
            let config_dir = PathBuf::from(appdata).join("OpenKKMServer");
            fs::create_dir_all(&config_dir)?;
            let settings_path = config_dir.join("settings.json");
            if fs::write(settings_path, &contents).is_ok() {
                return Ok(());
            }
        }

        if fs::write("settings.json", &contents).is_ok() {
            return Ok(());
        }

        fs::create_dir_all("config")?;
        fs::write("config/settings.json", contents)?;
        Ok(())
    }
}
