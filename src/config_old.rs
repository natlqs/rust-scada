//! # Configuration - Human-Friendly & Type-Safe
//!
//! Everything configurable - no more bad configurations!

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub logging: LoggingConfig,
    pub system: SystemConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            server: ServerConfig::default(),
            database: DatabaseConfig::default(),
            logging: LoggingConfig::default(),
            system: SystemConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub tls: bool,
    pub cors_origins: Vec<String>,
    pub max_connections: u32,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: "0.0.0.0".to_string(),
            port: 8080,
            tls: false,
            cors_origins: vec!["*".to_string()],
            max_connections: 1000,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    pub db_type: String,
    pub path: PathBuf,
    pub pool_size: u32,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        let mut path = PathBuf::from("./data");
        path.push("rustscada.db");

        Self {
            db_type: "sqlite".to_string(),
            path,
            pool_size: 10,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    pub level: String,
    pub file: Option<PathBuf>,
    pub console: bool,
    pub json_format: bool,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: "info".to_string(),
            file: None,
            console: true,
            json_format: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemConfig {
    pub max_tags: u32,
    pub scan_rate_ms: u32,
    pub history_retention_days: u32,
    pub enable_alarms: bool,
}

impl Default for SystemConfig {
    fn default() -> Self {
        Self {
            max_tags: 100000,
            scan_rate_ms: 100,
            history_retention_days: 365,
            enable_alarms: true,
        }
    }
}

impl Config {
    pub fn load() -> Self {
        Config::default()
    }
}