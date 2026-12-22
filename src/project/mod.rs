use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub description: String,
    pub version: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub modified_at: chrono::DateTime<chrono::Utc>,
    pub tags: Vec<crate::core::tag::Tag>,
    pub devices: Vec<crate::drivers::trait_def::DeviceConfig>,
    pub alarms: Vec<crate::core::tag::AlarmDefinition>,
    pub hmi: crate::hmi::types::HmiProject,
    pub settings: ProjectSettings,
}

impl Default for Project {
    fn default() -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: "New Project".to_string(),
            description: String::new(),
            version: "1.0".to_string(),
            created_at: chrono::Utc::now(),
            modified_at: chrono::Utc::now(),
            tags: Vec::new(),
            devices: Vec::new(),
            alarms: Vec::new(),
            hmi: crate::hmi::types::HmiProject::default(),
            settings: ProjectSettings::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectSettings {
    pub scan_rate_ms: u32,
    pub history_retention_days: u32,
    pub alarm_retention_days: u32,
    pub auto_save_interval_min: u32,
    pub enable_audit_log: bool,
    pub enable_remote_access: bool,
    pub remote_port: u16,
    pub language: String,
    pub theme: String,
    pub custom_properties: HashMap<String, String>,
}

impl Default for ProjectSettings {
    fn default() -> Self {
        Self {
            scan_rate_ms: 1000,
            history_retention_days: 30,
            alarm_retention_days: 90,
            auto_save_interval_min: 5,
            enable_audit_log: true,
            enable_remote_access: false,
            remote_port: 8080,
            language: "en".to_string(),
            theme: "dark".to_string(),
            custom_properties: HashMap::new(),
        }
    }
}
