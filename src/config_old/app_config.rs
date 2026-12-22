use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default = "default_server")]
    pub server: ServerConfig,
    #[serde(default = "default_database")]
    pub database: DatabaseConfig,
    #[serde(default = "default_logging")]
    pub logging: LoggingConfig,
    pub devices: Vec<DeviceConfig>,
    pub variables: Vec<VariableConfig>,
    #[serde(default)]
    pub alarms: Vec<AlarmConfig>,
    #[serde(default)]
    pub trends: Vec<TrendConfig>,
    #[serde(default)]
    pub users: Vec<UserConfig>,
}

fn default_server() -> ServerConfig {
    ServerConfig {
        host: "0.0.0.0".to_string(),
        port: 8080,
        static_files: Some("./frontend/dist".to_string()),
        tls_enabled: false,
        tls_cert: None,
        tls_key: None,
    }
}

fn default_database() -> DatabaseConfig {
    DatabaseConfig {
        path: "./data/scada.db".to_string(),
        max_connections: 10,
    }
}

fn default_logging() -> LoggingConfig {
    LoggingConfig {
        level: "info".to_string(),
        file: Some("./logs/scada.log".to_string()),
        max_size_mb: 100,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub static_files: Option<String>,
    #[serde(default)]
    pub tls_enabled: bool,
    pub tls_cert: Option<String>,
    pub tls_key: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    pub path: String,
    #[serde(default = "default_max_connections")]
    pub max_connections: u32,
}

fn default_max_connections() -> u32 {
    10
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    pub level: String,
    pub file: Option<String>,
    #[serde(default = "default_max_size")]
    pub max_size_mb: u32,
}

fn default_max_size() -> u32 {
    100
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceConfig {
    pub id: String,
    pub name: String,
    pub protocol: String,
    pub address: Option<String>,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_scan_rate")]
    pub default_scan_rate_ms: u32,
    #[serde(default)]
    pub config: Option<HashMap<String, serde_json::Value>>,
}

fn default_true() -> bool {
    true
}

fn default_scan_rate() -> u32 {
    1000
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VariableConfig {
    pub id: String,
    pub name: String,
    pub device_id: String,
    pub address: String,
    pub data_type: crate::data::DataType,
    #[serde(default = "default_scan_rate")]
    pub scan_rate_ms: u32,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub initial_value: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlarmConfig {
    pub id: String,
    pub name: String,
    pub variable_id: String,
    pub alarm_type: crate::alarms::AlarmType,
    #[serde(default = "default_priority")]
    pub priority: u8,
    pub message: String,
    #[serde(default)]
    pub limits: Option<crate::alarms::AlarmLimits>,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_priority() -> u8 {
    8
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendConfig {
    pub id: String,
    pub name: String,
    pub variable_ids: Vec<String>,
    #[serde(default = "default_sample_interval")]
    pub sample_interval_ms: u32,
    #[serde(default = "default_retention")]
    pub retention_days: u32,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_sample_interval() -> u32 {
    1000
}

fn default_retention() -> u32 {
    30
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserConfig {
    pub id: String,
    pub username: String,
    pub password: String,
    pub role: crate::users::Role,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

impl AppConfig {
    pub fn load<P: AsRef<Path>>(path: P) -> std::io::Result<Self> {
        let content = fs::read_to_string(path)?;
        
        serde_json::from_str(&content)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
    }

    pub fn load_or_default<P: AsRef<Path>>(path: P) -> Self {
        Self::load(path).unwrap_or_default()
    }

    pub fn save<P: AsRef<Path>>(&self, path: P) -> std::io::Result<()> {
        if let Some(parent) = path.as_ref().parent() {
            fs::create_dir_all(parent)?;
        }
        
        let content = serde_json::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        
        fs::write(path, content)
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            server: default_server(),
            database: default_database(),
            logging: default_logging(),
            devices: Vec::new(),
            variables: Vec::new(),
            alarms: Vec::new(),
            trends: Vec::new(),
            users: Vec::new(),
        }
    }
}

impl VariableConfig {
    pub fn to_variable(&self) -> crate::data::ProcessVariable {
        let mut var = crate::data::ProcessVariable::new(
            self.id.clone(),
            self.name.clone(),
            self.device_id.clone(),
            self.address.clone(),
            self.data_type.clone(),
            self.scan_rate_ms,
        );
        var.enabled = self.enabled;
        if let Some(ref val) = self.initial_value {
            if let Ok(parsed) = serde_json::from_value::<crate::data::Value>(val.clone()) {
                var.value = parsed;
                var.quality = crate::data::Quality::Good;
            }
        }
        var
    }
}

impl AlarmConfig {
    pub fn to_definition(&self) -> crate::alarms::AlarmDefinition {
        crate::alarms::AlarmDefinition {
            id: self.id.clone(),
            name: self.name.clone(),
            variable_id: self.variable_id.clone(),
            alarm_type: self.alarm_type,
            priority: self.priority,
            message: self.message.clone(),
            limits: self.limits.clone(),
            enabled: self.enabled,
        }
    }
}

impl UserConfig {
    pub fn to_user(&self) -> crate::users::User {
        crate::users::User::new(
            self.id.clone(),
            self.username.clone(),
            self.password.clone(),
            self.role,
        )
    }
}

impl AppConfig {
    pub fn with_simulator() -> Self {
        let mut config = Self::default();
        
        config.devices.push(DeviceConfig {
            id: "sim1".to_string(),
            name: "Simulator".to_string(),
            protocol: "simulator".to_string(),
            address: None,
            enabled: true,
            default_scan_rate_ms: 1000,
            config: None,
        });

        config.variables = vec![
            VariableConfig {
                id: "temp_tank_1".to_string(),
                name: "Temperature Tank 1".to_string(),
                device_id: "sim1".to_string(),
                address: "temp_tank_1".to_string(),
                data_type: crate::data::DataType::Real,
                scan_rate_ms: 500,
                enabled: true,
                initial_value: Some(serde_json::json!(50.0)),
            },
            VariableConfig {
                id: "temp_tank_2".to_string(),
                name: "Temperature Tank 2".to_string(),
                device_id: "sim1".to_string(),
                address: "temp_tank_2".to_string(),
                data_type: crate::data::DataType::Real,
                scan_rate_ms: 500,
                enabled: true,
                initial_value: Some(serde_json::json!(60.0)),
            },
            VariableConfig {
                id: "flow_rate".to_string(),
                name: "Flow Rate".to_string(),
                device_id: "sim1".to_string(),
                address: "flow_rate".to_string(),
                data_type: crate::data::DataType::Real,
                scan_rate_ms: 1000,
                enabled: true,
                initial_value: Some(serde_json::json!(100.0)),
            },
            VariableConfig {
                id: "pressure".to_string(),
                name: "Pressure".to_string(),
                device_id: "sim1".to_string(),
                address: "pressure".to_string(),
                data_type: crate::data::DataType::Real,
                scan_rate_ms: 1000,
                enabled: true,
                initial_value: Some(serde_json::json!(3.0)),
            },
            VariableConfig {
                id: "level_tank_1".to_string(),
                name: "Level Tank 1".to_string(),
                device_id: "sim1".to_string(),
                address: "level_tank_1".to_string(),
                data_type: crate::data::DataType::Real,
                scan_rate_ms: 500,
                enabled: true,
                initial_value: Some(serde_json::json!(50.0)),
            },
            VariableConfig {
                id: "level_tank_2".to_string(),
                name: "Level Tank 2".to_string(),
                device_id: "sim1".to_string(),
                address: "level_tank_2".to_string(),
                data_type: crate::data::DataType::Real,
                scan_rate_ms: 500,
                enabled: true,
                initial_value: Some(serde_json::json!(40.0)),
            },
            VariableConfig {
                id: "pump_running".to_string(),
                name: "Pump Running".to_string(),
                device_id: "sim1".to_string(),
                address: "pump_running".to_string(),
                data_type: crate::data::DataType::Bool,
                scan_rate_ms: 1000,
                enabled: true,
                initial_value: Some(serde_json::json!(true)),
            },
            VariableConfig {
                id: "valve_open".to_string(),
                name: "Valve Open".to_string(),
                device_id: "sim1".to_string(),
                address: "valve_open".to_string(),
                data_type: crate::data::DataType::Real,
                scan_rate_ms: 1000,
                enabled: true,
                initial_value: Some(serde_json::json!(75.0)),
            },
        ];

        config.alarms = vec![
            AlarmConfig {
                id: "high_temp_1".to_string(),
                name: "High Temperature Tank 1".to_string(),
                variable_id: "temp_tank_1".to_string(),
                alarm_type: crate::alarms::AlarmType::High,
                priority: 1,
                message: "Temperature Tank 1 exceeded 70°C".to_string(),
                limits: Some(crate::alarms::AlarmLimits {
                    h: Some(70.0),
                    hh: Some(80.0),
                    l: None,
                    ll: None,
                    deadband: 2.0,
                }),
                enabled: true,
            },
            AlarmConfig {
                id: "high_temp_2".to_string(),
                name: "High Temperature Tank 2".to_string(),
                variable_id: "temp_tank_2".to_string(),
                alarm_type: crate::alarms::AlarmType::High,
                priority: 1,
                message: "Temperature Tank 2 exceeded 80°C".to_string(),
                limits: Some(crate::alarms::AlarmLimits {
                    h: Some(80.0),
                    hh: Some(90.0),
                    l: None,
                    ll: None,
                    deadband: 2.0,
                }),
                enabled: true,
            },
            AlarmConfig {
                id: "low_level_1".to_string(),
                name: "Low Level Tank 1".to_string(),
                variable_id: "level_tank_1".to_string(),
                alarm_type: crate::alarms::AlarmType::Low,
                priority: 2,
                message: "Level Tank 1 below 20%".to_string(),
                limits: Some(crate::alarms::AlarmLimits {
                    h: None,
                    hh: None,
                    l: Some(20.0),
                    ll: Some(10.0),
                    deadband: 2.0,
                }),
                enabled: true,
            },
        ];

        config.users = vec![
            UserConfig {
                id: "admin".to_string(),
                username: "admin".to_string(),
                password: "admin123".to_string(),
                role: crate::users::Role::Admin,
                enabled: true,
            },
            UserConfig {
                id: "operator".to_string(),
                username: "operator".to_string(),
                password: "operator123".to_string(),
                role: crate::users::Role::Operator,
                enabled: true,
            },
        ];

        config
    }
}
