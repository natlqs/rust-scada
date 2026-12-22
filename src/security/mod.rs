use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub username: String,
    pub display_name: String,
    pub email: String,
    pub role: UserRole,
    pub enabled: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub last_login: Option<chrono::DateTime<chrono::Utc>>,
    pub permissions: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UserRole {
    Administrator,
    Engineer,
    Operator,
    Viewer,
    Guest,
}

impl UserRole {
    pub fn permissions(&self) -> Vec<String> {
        match self {
            UserRole::Administrator => vec![
                "*".to_string(),
            ],
            UserRole::Engineer => vec![
                "tag.read".to_string(),
                "tag.write".to_string(),
                "alarm.read".to_string(),
                "alarm.ack".to_string(),
                "device.read".to_string(),
                "device.write".to_string(),
                "hmi.design".to_string(),
                "hmi.view".to_string(),
                "trend.read".to_string(),
                "project.read".to_string(),
                "project.write".to_string(),
            ],
            UserRole::Operator => vec![
                "tag.read".to_string(),
                "tag.write".to_string(),
                "alarm.read".to_string(),
                "alarm.ack".to_string(),
                "hmi.view".to_string(),
                "trend.read".to_string(),
            ],
            UserRole::Viewer => vec![
                "tag.read".to_string(),
                "alarm.read".to_string(),
                "hmi.view".to_string(),
                "trend.read".to_string(),
            ],
            UserRole::Guest => vec![
                "tag.read".to_string(),
                "hmi.view".to_string(),
            ],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLog {
    pub id: String,
    pub user: String,
    pub action: String,
    pub resource: String,
    pub details: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub ip_address: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityPolicy {
    pub password_min_length: usize,
    pub password_require_uppercase: bool,
    pub password_require_numbers: bool,
    pub password_require_special: bool,
    pub session_timeout_min: u32,
    pub max_login_attempts: u32,
    pub lockout_duration_min: u32,
    pub require_password_change_days: u32,
    pub enable_two_factor: bool,
    pub allowed_ip_ranges: Vec<String>,
}

impl Default for SecurityPolicy {
    fn default() -> Self {
        Self {
            password_min_length: 8,
            password_require_uppercase: true,
            password_require_numbers: true,
            password_require_special: false,
            session_timeout_min: 30,
            max_login_attempts: 5,
            lockout_duration_min: 15,
            require_password_change_days: 90,
            enable_two_factor: false,
            allowed_ip_ranges: vec!["0.0.0.0/0".to_string()],
        }
    }
}
