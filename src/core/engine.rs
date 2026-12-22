use std::sync::Arc;
use std::collections::VecDeque;
use dashmap::DashMap;
use parking_lot::RwLock;
use chrono::{DateTime, Utc};
use tracing;

use super::tag::*;
use super::value::{Value, TagValue};
use super::quality::Quality;
use super::event_bus::{EventBus, ScadaEvent, SystemHealth};

const MAX_HISTORY_SAMPLES: usize = 5000;

#[derive(Debug, Clone)]
pub struct TagStore {
    tags: Arc<DashMap<TagId, Tag>>,
    history: Arc<DashMap<TagId, VecDeque<HistoricalSample>>>,
}

impl Default for TagStore {
    fn default() -> Self {
        Self::new()
    }
}

impl TagStore {
    pub fn new() -> Self {
        Self {
            tags: Arc::new(DashMap::new()),
            history: Arc::new(DashMap::new()),
        }
    }

    pub fn insert(&self, tag: Tag) {
        let id = tag.id.clone();
        self.tags.insert(id.clone(), tag);
        self.history.insert(id, VecDeque::with_capacity(MAX_HISTORY_SAMPLES));
    }

    pub fn get(&self, id: &TagId) -> Option<Tag> {
        self.tags.get(id).map(|r| r.clone())
    }

    pub fn get_by_name(&self, name: &str) -> Option<Tag> {
        self.tags.iter().find(|entry| entry.value().name == name).map(|entry| entry.value().clone())
    }

    pub fn get_all(&self) -> Vec<Tag> {
        self.tags.iter().map(|r| r.value().clone()).collect()
    }

    pub fn get_by_device(&self, device_id: &str) -> Vec<Tag> {
        self.tags.iter()
            .filter(|entry| entry.value().device_id == device_id)
            .map(|entry| entry.value().clone())
            .collect()
    }

    pub fn get_by_group(&self, group: &str) -> Vec<Tag> {
        self.tags.iter()
            .filter(|entry| entry.value().group.as_ref() == Some(&group.to_string()))
            .map(|entry| entry.value().clone())
            .collect()
    }

    pub fn update(&self, id: &TagId, value: Value, quality: Quality) -> Option<Tag> {
        if let Some(mut tag) = self.tags.get_mut(id) {
            let old_value = tag.current_value.value.clone();
            tag.update(value.clone(), quality);

            if let Some(mut hist) = self.history.get_mut(id) {
                hist.push_back(HistoricalSample {
                    timestamp: Utc::now(),
                    value: value.clone(),
                    quality,
                });
                if hist.len() > MAX_HISTORY_SAMPLES {
                    hist.pop_front();
                }
            }

            Some(tag.clone())
        } else {
            None
        }
    }

    pub fn set_value(&self, id: &TagId, tag_value: TagValue) -> Option<Tag> {
        if let Some(mut tag) = self.tags.get_mut(id) {
            tag.set_value(tag_value);
            Some(tag.clone())
        } else {
            None
        }
    }

    pub fn get_history(&self, id: &TagId, limit: usize) -> Vec<HistoricalSample> {
        self.history.get(id)
            .map(|h| h.iter().rev().take(limit).cloned().collect())
            .unwrap_or_default()
    }

    pub fn get_history_range(&self, id: &TagId, start: DateTime<Utc>, end: DateTime<Utc>) -> Vec<HistoricalSample> {
        self.history.get(id)
            .map(|h| h.iter()
                .filter(|s| s.timestamp >= start && s.timestamp <= end)
                .cloned()
                .collect())
            .unwrap_or_default()
    }

    pub fn remove(&self, id: &TagId) -> Option<Tag> {
        self.history.remove(id);
        self.tags.remove(id).map(|(_, t)| t)
    }

    pub fn count(&self) -> usize {
        self.tags.len()
    }

    pub fn exists(&self, id: &TagId) -> bool {
        self.tags.contains_key(id)
    }
}

pub struct ScadaEngine {
    pub tags: TagStore,
    pub event_bus: EventBus,
    pub alarms: Arc<RwLock<Vec<AlarmDefinition>>>,
    pub alarm_events: Arc<RwLock<VecDeque<AlarmEvent>>>,
    pub max_alarm_history: usize,
}

impl Default for ScadaEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl ScadaEngine {
    pub fn new() -> Self {
        Self {
            tags: TagStore::new(),
            event_bus: EventBus::new(10000),
            alarms: Arc::new(RwLock::new(Vec::new())),
            alarm_events: Arc::new(RwLock::new(VecDeque::with_capacity(10000))),
            max_alarm_history: 10000,
        }
    }

    pub fn subscribe(&self) -> tokio::sync::broadcast::Receiver<ScadaEvent> {
        self.event_bus.subscribe()
    }

    pub fn update_tag(&self, id: &TagId, value: Value, quality: Quality) {
        if let Some(tag) = self.tags.update(id, value.clone(), quality) {
            self.event_bus.emit_tag_updated(id.clone(), value.clone(), quality);

            if tag.current_value.value != value {
                self.event_bus.emit_tag_changed(id.clone(), tag.current_value.value.clone(), value.clone());
            }

            self.check_tag_alarms(id, &tag);
        }
    }

    pub fn write_tag(&self, id: &TagId, value: Value) -> Result<(), String> {
        if let Some(tag) = self.tags.get(id) {
            if tag.read_only {
                return Err("Tag is read-only".to_string());
            }
            self.update_tag(id, value, Quality::Good);
            Ok(())
        } else {
            Err("Tag not found".to_string())
        }
    }

    fn check_tag_alarms(&self, tag_id: &TagId, tag: &Tag) {
        let alarms = self.alarms.read();

        for alarm in alarms.iter() {
            if alarm.tag_id == *tag_id && alarm.enabled && tag.alarm_enabled {
                let should_trigger = tag.is_in_alarm(&alarm.condition);
                let current_state = self.get_alarm_current_state(&alarm.id);

                if should_trigger && current_state == AlarmState::Inactive {
                    let event = AlarmEvent {
                        id: uuid::Uuid::new_v4().to_string(),
                        alarm_id: alarm.id.clone(),
                        tag_id: tag_id.clone(),
                        state: AlarmState::ActiveUnacknowledged,
                        value: tag.current_value.value.clone(),
                        timestamp: Utc::now(),
                        acknowledged_by: None,
                        acknowledged_at: None,
                        notes: None,
                    };

                    self.event_bus.emit_alarm_triggered(event.clone());

                    let mut history = self.alarm_events.write();
                    history.push_back(event);
                    if history.len() > self.max_alarm_history {
                        history.pop_front();
                    }

                    tracing::warn!(
                        "ALARM TRIGGERED: {} - {} (Priority: {:?})",
                        alarm.name, alarm.message, alarm.priority
                    );
                } else if !should_trigger && current_state != AlarmState::Inactive {
                    let event = AlarmEvent {
                        id: uuid::Uuid::new_v4().to_string(),
                        alarm_id: alarm.id.clone(),
                        tag_id: tag_id.clone(),
                        state: AlarmState::Inactive,
                        value: tag.current_value.value.clone(),
                        timestamp: Utc::now(),
                        acknowledged_by: None,
                        acknowledged_at: None,
                        notes: None,
                    };

                    let mut history = self.alarm_events.write();
                    history.push_back(event);

                    tracing::info!("ALARM CLEARED: {}", alarm.name);
                }
            }
        }
    }

    fn get_alarm_current_state(&self, alarm_id: &str) -> AlarmState {
        let history = self.alarm_events.read();
        history.iter()
            .rev()
            .find(|e| e.alarm_id == alarm_id)
            .map(|e| e.state)
            .unwrap_or(AlarmState::Inactive)
    }

    pub fn acknowledge_alarm(&self, alarm_id: &str, user: &str, notes: Option<String>) -> Result<(), String> {
        let mut history = self.alarm_events.write();

        if let Some(event) = history.iter_mut().rev().find(|e| e.alarm_id == alarm_id && e.state == AlarmState::ActiveUnacknowledged) {
            event.state = AlarmState::ActiveAcknowledged;
            event.acknowledged_by = Some(user.to_string());
            event.acknowledged_at = Some(Utc::now());
            event.notes = notes;

            self.event_bus.emit(ScadaEvent::AlarmAcknowledged {
                alarm_id: alarm_id.to_string(),
                acknowledged_by: user.to_string(),
                timestamp: Utc::now(),
            });

            tracing::info!("ALARM ACKNOWLEDGED: {} by {}", alarm_id, user);
            Ok(())
        } else {
            Err("Alarm not found or already acknowledged".to_string())
        }
    }

    pub fn add_alarm(&self, alarm: AlarmDefinition) {
        self.alarms.write().push(alarm);
    }

    pub fn remove_alarm(&self, alarm_id: &str) -> bool {
        let mut alarms = self.alarms.write();
        let len = alarms.len();
        alarms.retain(|a| a.id != alarm_id);
        alarms.len() < len
    }

    pub fn get_alarms(&self) -> Vec<AlarmDefinition> {
        self.alarms.read().clone()
    }

    pub fn get_active_alarms(&self) -> Vec<AlarmEvent> {
        let history = self.alarm_events.read();
        history.iter()
            .filter(|e| matches!(e.state, AlarmState::ActiveUnacknowledged | AlarmState::ActiveAcknowledged))
            .cloned()
            .collect()
    }

    pub fn get_alarm_history(&self, limit: usize) -> Vec<AlarmEvent> {
        let history = self.alarm_events.read();
        history.iter().rev().take(limit).cloned().collect()
    }

    pub fn system_status(&self) -> SystemStatus {
        let total_tags = self.tags.count();
        let active_alarms = self.get_active_alarms().len();

        let health = if active_alarms > 10 {
            SystemHealth::Critical
        } else if active_alarms > 5 {
            SystemHealth::Warning
        } else if active_alarms > 0 {
            SystemHealth::Degraded
        } else {
            SystemHealth::Healthy
        };

        SystemStatus {
            connected_devices: 0,
            total_tags,
            active_alarms,
            health,
        }
    }

    pub fn emit_system_status(&self) {
        let status = self.system_status();
        self.event_bus.emit(ScadaEvent::SystemStatus {
            connected_devices: status.connected_devices,
            total_tags: status.total_tags,
            active_alarms: status.active_alarms,
            health: status.health,
        });
    }
}

#[derive(Debug, Clone)]
pub struct SystemStatus {
    pub connected_devices: usize,
    pub total_tags: usize,
    pub active_alarms: usize,
    pub health: SystemHealth,
}
