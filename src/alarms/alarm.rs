use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AlarmType {
    Digital,
    HighHigh,
    High,
    Low,
    LowLow,
    Deviation,
    RateOfChange,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AlarmState {
    Inactive,
    ActiveUnack,
    ActiveAck,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlarmLimits {
    pub hh: Option<f64>,
    pub h: Option<f64>,
    pub l: Option<f64>,
    pub ll: Option<f64>,
    #[serde(default)]
    pub deadband: f64,
}

impl Default for AlarmLimits {
    fn default() -> Self {
        Self {
            hh: None,
            h: None,
            l: None,
            ll: None,
            deadband: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlarmDefinition {
    pub id: String,
    pub name: String,
    pub variable_id: String,
    pub alarm_type: AlarmType,
    pub priority: u8,
    pub message: String,
    pub limits: Option<AlarmLimits>,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_true() -> bool {
    true
}

impl AlarmDefinition {
    pub fn check(&self, value: f64, deadband: f64) -> Option<AlarmState> {
        if !self.enabled {
            return None;
        }

        let limits = self.limits.as_ref()?;

        match self.alarm_type {
            AlarmType::Digital => None,
            AlarmType::HighHigh => {
                if let Some(hh) = limits.hh {
                    if value >= hh {
                        return Some(AlarmState::ActiveUnack);
                    }
                }
                Some(AlarmState::Inactive)
            }
            AlarmType::High => {
                if let Some(h) = limits.h {
                    if value >= h + deadband {
                        return Some(AlarmState::ActiveUnack);
                    } else if value < h - deadband {
                        return Some(AlarmState::Inactive);
                    }
                }
                None
            }
            AlarmType::Low => {
                if let Some(l) = limits.l {
                    if value <= l - deadband {
                        return Some(AlarmState::ActiveUnack);
                    } else if value > l + deadband {
                        return Some(AlarmState::Inactive);
                    }
                }
                None
            }
            AlarmType::LowLow => {
                if let Some(ll) = limits.ll {
                    if value <= ll {
                        return Some(AlarmState::ActiveUnack);
                    }
                }
                Some(AlarmState::Inactive)
            }
            AlarmType::Deviation => None,
            AlarmType::RateOfChange => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlarmEvent {
    pub id: String,
    pub alarm_id: String,
    pub state: AlarmState,
    pub value: f64,
    pub timestamp: DateTime<Utc>,
    pub acknowledged_by: Option<String>,
    pub acknowledged_at: Option<DateTime<Utc>>,
}

impl AlarmEvent {
    pub fn new(alarm_id: String, state: AlarmState, value: f64) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            alarm_id,
            state,
            value,
            timestamp: Utc::now(),
            acknowledged_by: None,
            acknowledged_at: None,
        }
    }

    pub fn acknowledge(&mut self, user_id: String) {
        self.acknowledged_by = Some(user_id);
        self.acknowledged_at = Some(Utc::now());
        if self.state == AlarmState::ActiveUnack {
            self.state = AlarmState::ActiveAck;
        }
    }

    pub fn deactivate(&mut self) {
        self.state = AlarmState::Inactive;
    }
}
