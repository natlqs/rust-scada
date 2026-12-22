use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;
use chrono::{DateTime, Utc};

use super::tag::{AlarmEvent, AlarmState, TagId};
use super::quality::Quality;
use super::value::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "event_type", content = "data")]
pub enum ScadaEvent {
    TagUpdated {
        tag_id: TagId,
        value: Value,
        quality: Quality,
        timestamp: DateTime<Utc>,
    },
    TagChanged {
        tag_id: TagId,
        old_value: Value,
        new_value: Value,
        timestamp: DateTime<Utc>,
    },
    AlarmTriggered {
        alarm: AlarmEvent,
    },
    AlarmAcknowledged {
        alarm_id: String,
        acknowledged_by: String,
        timestamp: DateTime<Utc>,
    },
    AlarmCleared {
        alarm_id: String,
        timestamp: DateTime<Utc>,
    },
    DeviceConnected {
        device_id: String,
        protocol: String,
        timestamp: DateTime<Utc>,
    },
    DeviceDisconnected {
        device_id: String,
        reason: String,
        timestamp: DateTime<Utc>,
    },
    DeviceError {
        device_id: String,
        error: String,
        timestamp: DateTime<Utc>,
    },
    SystemStatus {
        connected_devices: usize,
        total_tags: usize,
        active_alarms: usize,
        health: SystemHealth,
    },
    UserAction {
        user: String,
        action: String,
        details: String,
        timestamp: DateTime<Utc>,
    },
    ProjectLoaded {
        project_name: String,
        timestamp: DateTime<Utc>,
    },
    ProjectSaved {
        project_name: String,
        timestamp: DateTime<Utc>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SystemHealth {
    Healthy,
    Degraded,
    Warning,
    Critical,
}

pub struct EventBus {
    sender: broadcast::Sender<ScadaEvent>,
}

impl EventBus {
    pub fn new(capacity: usize) -> Self {
        let (sender, _) = broadcast::channel(capacity);
        Self { sender }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<ScadaEvent> {
        self.sender.subscribe()
    }

    pub fn emit(&self, event: ScadaEvent) {
        let _ = self.sender.send(event);
    }

    pub fn emit_tag_updated(&self, tag_id: TagId, value: Value, quality: Quality) {
        self.emit(ScadaEvent::TagUpdated {
            tag_id,
            value,
            quality,
            timestamp: Utc::now(),
        });
    }

    pub fn emit_tag_changed(&self, tag_id: TagId, old_value: Value, new_value: Value) {
        self.emit(ScadaEvent::TagChanged {
            tag_id,
            old_value,
            new_value,
            timestamp: Utc::now(),
        });
    }

    pub fn emit_alarm_triggered(&self, alarm: AlarmEvent) {
        self.emit(ScadaEvent::AlarmTriggered { alarm });
    }

    pub fn emit_device_connected(&self, device_id: String, protocol: String) {
        self.emit(ScadaEvent::DeviceConnected {
            device_id,
            protocol,
            timestamp: Utc::now(),
        });
    }

    pub fn emit_device_disconnected(&self, device_id: String, reason: String) {
        self.emit(ScadaEvent::DeviceDisconnected {
            device_id,
            reason,
            timestamp: Utc::now(),
        });
    }

    pub fn emit_device_error(&self, device_id: String, error: String) {
        self.emit(ScadaEvent::DeviceError {
            device_id,
            error,
            timestamp: Utc::now(),
        });
    }

    pub fn emit_user_action(&self, user: String, action: String, details: String) {
        self.emit(ScadaEvent::UserAction {
            user,
            action,
            details,
            timestamp: Utc::now(),
        });
    }

    pub fn subscriber_count(&self) -> usize {
        self.sender.receiver_count()
    }
}

impl Clone for EventBus {
    fn clone(&self) -> Self {
        Self {
            sender: self.sender.clone(),
        }
    }
}
