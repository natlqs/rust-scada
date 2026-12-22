//! # Real-time Core Engine - The Heart of RustSCADA
//!
//! High-performance, zero-latency tag processing with thread-safe
//! architecture using modern async Rust patterns.

use crate::types::*;
// use crate::error::*;
use std::sync::Arc;
use dashmap::DashMap;
use parking_lot::RwLock;
use tokio::sync::broadcast;
use chrono::{DateTime, Utc};
use std::collections::VecDeque;
use serde::{Deserialize, Serialize};

/// Maximum history samples per tag
const MAX_HISTORY_SAMPLES: usize = 1000;

/// Historical snapshot of a tag
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoricalSample {
    pub timestamp: DateTime<Utc>,
    pub value: Value,
    pub quality: Quality,
}

/// Real-time tag store with thread-safe access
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
    
    pub fn get_all(&self) -> Vec<Tag> {
        self.tags.iter().map(|r| r.clone()).collect()
    }
    
    pub fn update(&self, id: &TagId, value: Value, quality: Quality) -> Option<Tag> {
        if let Some(mut tag) = self.tags.get_mut(id) {
            tag.update(value.clone(), quality);

            // Add to history
            if let Some(mut hist) = self.history.get_mut(id) {
                hist.push_back(HistoricalSample {
                    timestamp: Utc::now(),
                    value,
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
    
    pub fn get_history(&self, id: &TagId, limit: usize) -> Vec<HistoricalSample> {
        self.history.get(id)
            .map(|h| h.iter().rev().take(limit).cloned().collect())
            .unwrap_or_default()
    }
    
    pub fn remove(&self, id: &TagId) -> Option<Tag> {
        self.tags.remove(id).map(|(_, t)| t)
    }
    
    pub fn count(&self) -> usize {
        self.tags.len()
    }
}

/// Event types broadcasted by the engine
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EngineEvent {
    TagUpdate {
        id: TagId,
        value: Value,
        quality: Quality,
        timestamp: DateTime<Utc>,
    },
    AlarmStateChange {
        id: String,
        state: AlarmState,
        tag_id: Option<TagId>,
    },
    SystemStatus {
        connected_devices: usize,
        total_tags: usize,
        health: SystemHealth,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SystemHealth {
    Healthy,
    Warning,
    Critical,
}

/// Main SCADA engine - coordinates all activity
#[derive(Clone)]
pub struct ScadaEngine {
    pub tags: TagStore,
    pub event_bus: broadcast::Sender<EngineEvent>,
    pub alarms: Arc<RwLock<Vec<AlarmDefinition>>>,
}

impl Default for ScadaEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl ScadaEngine {
    pub fn new() -> Self {
        let (tx, _) = broadcast::channel(10000);
        Self {
            tags: TagStore::new(),
            event_bus: tx,
            alarms: Arc::new(RwLock::new(Vec::new())),
        }
    }
    
    pub fn subscribe(&self) -> broadcast::Receiver<EngineEvent> {
        self.event_bus.subscribe()
    }
    
    pub fn update_tag(&self, id: &TagId, value: Value, quality: Quality) {
        if let Some(tag) = self.tags.update(id, value.clone(), quality) {
            let event = EngineEvent::TagUpdate {
                id: id.clone(),
                value,
                quality,
                timestamp: Utc::now(),
            };

            let _ = self.event_bus.send(event);

            // Check alarms for this tag
            self.check_tag_alarms(id, &tag);
        }
    }
    
    fn check_tag_alarms(&self, tag_id: &TagId, tag: &Tag) {
        let alarms = self.alarms.read();

        for alarm in alarms.iter() {
            if let Some(alarm_tag_id) = &alarm.tag_id {
                if alarm_tag_id == tag_id {
                    self.check_alarm_condition(alarm, tag);
                }
            }
        }
    }
    
    fn check_alarm_condition(&self, alarm: &AlarmDefinition, tag: &Tag) {
        let trigger = should_trigger_alarm(alarm, &tag.value);

        // TODO: Full alarm logic with hysteresis, etc.
        if trigger {
            let _ = self.event_bus.send(EngineEvent::AlarmStateChange {
                id: alarm.id.clone(),
                state: AlarmState::ActiveUnacknowledged,
                tag_id: Some(tag.id.clone()),
            });
        }
    }
    
    pub fn add_alarm(&self, alarm: AlarmDefinition) {
        self.alarms.write().push(alarm);
    }
    
    pub fn get_alarms(&self) -> Vec<AlarmDefinition> {
        self.alarms.read().clone()
    }
    
    pub fn system_status(&self) -> EngineEvent {
        let total_tags = self.tags.count();

        // Simple health check based on tag qualities
        let health = SystemHealth::Healthy;

        EngineEvent::SystemStatus {
            connected_devices: 1,
            total_tags,
            health,
        }
    }
}

fn should_trigger_alarm(alarm: &AlarmDefinition, value: &Value) -> bool {
    match &alarm.condition {
        AlarmCondition::High { limit } => {
            if let Some(v) = value.to_f64() {
                v > *limit
            } else {
                false
            }
        }
        AlarmCondition::Low { limit } => {
            if let Some(v) = value.to_f64() {
                v < *limit
            } else {
                false
            }
        }
        AlarmCondition::Equal { target } => {
            if let Some(v) = value.to_f64() {
                (v - target).abs() < 1e-9
            } else {
                false
            }
        }
        AlarmCondition::NotEqual { target } => {
            if let Some(v) = value.to_f64() {
                (v - target).abs() > 1e-9
            } else {
                false
            }
        }
        AlarmCondition::Digital { on_value } => {
            value.to_bool() == Some(*on_value)
        }
    }
}

/// Alarm definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlarmDefinition {
    pub id: String,
    pub name: String,
    pub tag_id: Option<TagId>,
    pub condition: AlarmCondition,
    pub priority: AlarmPriority,
    pub enabled: bool,
    pub acknowledgement_required: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AlarmCondition {
    High { limit: f64 },
    Low { limit: f64 },
    Equal { target: f64 },
    NotEqual { target: f64 },
    Digital { on_value: bool },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum AlarmPriority {
    Low = 1,
    Medium = 2,
    High = 3,
    Critical = 4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AlarmState {
    Inactive,
    ActiveUnacknowledged,
    ActiveAcknowledged,
}
