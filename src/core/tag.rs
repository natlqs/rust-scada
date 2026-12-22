use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::value::{DataType, TagValue, Value};
use super::quality::Quality;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TagId(pub Uuid);

impl TagId {
    pub fn new() -> Self {
        TagId(Uuid::new_v4())
    }

    pub fn from_str(s: &str) -> Result<Self, uuid::Error> {
        Ok(TagId(Uuid::parse_str(s)?))
    }
}

impl Default for TagId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for TagId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<Uuid> for TagId {
    fn from(u: Uuid) -> Self {
        TagId(u)
    }
}

impl AsRef<Uuid> for TagId {
    fn as_ref(&self) -> &Uuid {
        &self.0
    }
}

impl std::ops::Deref for TagId {
    type Target = Uuid;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tag {
    pub id: TagId,
    pub name: String,
    pub description: String,
    pub data_type: DataType,
    pub address: String,
    pub device_id: String,
    pub scan_rate_ms: u32,
    pub enabled: bool,
    pub read_only: bool,
    pub current_value: TagValue,
    pub engineering_unit: Option<String>,
    pub scale_min: Option<f64>,
    pub scale_max: Option<f64>,
    pub display_precision: Option<usize>,
    pub format_string: Option<String>,
    pub deadband: Option<f64>,
    pub log_history: bool,
    pub alarm_enabled: bool,
    pub group: Option<String>,
    pub metadata: std::collections::HashMap<String, String>,
}

impl Tag {
    pub fn new(
        name: String,
        description: String,
        data_type: DataType,
        address: String,
        device_id: String,
    ) -> Self {
        let default_value = data_type.default_value();
        Self {
            id: TagId::new(),
            name,
            description,
            data_type,
            address,
            device_id,
            scan_rate_ms: 1000,
            enabled: true,
            read_only: false,
            current_value: TagValue::new(default_value, Quality::Bad),
            engineering_unit: None,
            scale_min: None,
            scale_max: None,
            display_precision: None,
            format_string: None,
            deadband: None,
            log_history: true,
            alarm_enabled: true,
            group: None,
            metadata: std::collections::HashMap::new(),
        }
    }

    pub fn update(&mut self, value: Value, quality: Quality) {
        self.current_value = TagValue::new(value, quality);
    }

    pub fn set_value(&mut self, tag_value: TagValue) {
        self.current_value = tag_value;
    }

    pub fn get_scaled_value(&self) -> Option<f64> {
        let raw = self.current_value.value.to_f64()?;
        match (self.scale_min, self.scale_max) {
            (Some(min), Some(max)) if min != max => {
                Some(((raw - min) / (max - min)).clamp(0.0, 1.0))
            }
            _ => Some(raw),
        }
    }

    pub fn format_value(&self) -> String {
        let raw = if let Some(prec) = self.display_precision {
            self.current_value.value.format_with_precision(Some(prec))
        } else {
            self.current_value.value.to_string()
        };

        match (&self.format_string, &self.engineering_unit) {
            (Some(fmt), Some(unit)) => fmt.replace("{value}", &raw).replace("{unit}", unit),
            (Some(fmt), None) => fmt.replace("{value}", &raw),
            (None, Some(unit)) => format!("{} {}", raw, unit),
            (None, None) => raw,
        }
    }

    pub fn is_in_alarm(&self, condition: &AlarmCondition) -> bool {
        match condition {
            AlarmCondition::High { limit } => {
                self.current_value.value.to_f64().map(|v| v > *limit).unwrap_or(false)
            }
            AlarmCondition::HighHigh { limit } => {
                self.current_value.value.to_f64().map(|v| v > *limit).unwrap_or(false)
            }
            AlarmCondition::Low { limit } => {
                self.current_value.value.to_f64().map(|v| v < *limit).unwrap_or(false)
            }
            AlarmCondition::LowLow { limit } => {
                self.current_value.value.to_f64().map(|v| v < *limit).unwrap_or(false)
            }
            AlarmCondition::Equal { target } => {
                self.current_value.value.to_f64().map(|v| (v - target).abs() < 1e-9).unwrap_or(false)
            }
            AlarmCondition::NotEqual { target } => {
                self.current_value.value.to_f64().map(|v| (v - target).abs() > 1e-9).unwrap_or(false)
            }
            AlarmCondition::Digital { on_value } => {
                self.current_value.value.to_bool().map(|v| v == *on_value).unwrap_or(false)
            }
            AlarmCondition::RateOfChange { limit } => {
                false
            }
            AlarmCondition::Deviation { setpoint, deviation } => {
                self.current_value.value.to_f64()
                    .map(|v| (v - setpoint).abs() > *deviation)
                    .unwrap_or(false)
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AlarmCondition {
    High { limit: f64 },
    HighHigh { limit: f64 },
    Low { limit: f64 },
    LowLow { limit: f64 },
    Equal { target: f64 },
    NotEqual { target: f64 },
    Digital { on_value: bool },
    RateOfChange { limit: f64 },
    Deviation { setpoint: f64, deviation: f64 },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlarmDefinition {
    pub id: String,
    pub name: String,
    pub tag_id: TagId,
    pub condition: AlarmCondition,
    pub priority: AlarmPriority,
    pub enabled: bool,
    pub acknowledgement_required: bool,
    pub message: String,
    pub sound_enabled: bool,
    pub auto_acknowledge_after_sec: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum AlarmPriority {
    Information = 0,
    Low = 1,
    Medium = 2,
    High = 3,
    Critical = 4,
    Emergency = 5,
}

impl AlarmPriority {
    pub fn to_color(&self) -> &'static str {
        match self {
            AlarmPriority::Information => "#3b82f6",
            AlarmPriority::Low => "#22c55e",
            AlarmPriority::Medium => "#eab308",
            AlarmPriority::High => "#f97316",
            AlarmPriority::Critical => "#ef4444",
            AlarmPriority::Emergency => "#dc2626",
        }
    }

    pub fn to_label(&self) -> &'static str {
        match self {
            AlarmPriority::Information => "INFO",
            AlarmPriority::Low => "LOW",
            AlarmPriority::Medium => "MED",
            AlarmPriority::High => "HIGH",
            AlarmPriority::Critical => "CRIT",
            AlarmPriority::Emergency => "EMRG",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AlarmState {
    Inactive,
    ActiveUnacknowledged,
    ActiveAcknowledged,
    Shelved,
    Suppressed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlarmEvent {
    pub id: String,
    pub alarm_id: String,
    pub tag_id: TagId,
    pub state: AlarmState,
    pub value: Value,
    pub timestamp: DateTime<Utc>,
    pub acknowledged_by: Option<String>,
    pub acknowledged_at: Option<DateTime<Utc>>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoricalSample {
    pub timestamp: DateTime<Utc>,
    pub value: Value,
    pub quality: Quality,
}
