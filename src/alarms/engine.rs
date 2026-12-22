use crate::alarms::alarm::{AlarmDefinition, AlarmEvent, AlarmState};
use crate::data::variable::{Value, VariableStore};
use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::broadcast;

pub struct AlarmEngine {
    definitions: Arc<RwLock<HashMap<String, AlarmDefinition>>>,
    active_alarms: Arc<RwLock<HashMap<String, AlarmState>>>,
    notifier: broadcast::Sender<AlarmEvent>,
}

impl Default for AlarmEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl AlarmEngine {
    pub fn new() -> Self {
        let (notifier, _) = broadcast::channel(1024);
        Self {
            definitions: Arc::new(RwLock::new(HashMap::new())),
            active_alarms: Arc::new(RwLock::new(HashMap::new())),
            notifier: Arc::new(notifier),
        }
    }

    pub fn add_definition(&self, definition: AlarmDefinition) {
        self.definitions.write().insert(definition.id.clone(), definition);
    }

    pub fn get_definition(&self, id: &str) -> Option<AlarmDefinition> {
        self.definitions.read().get(id).cloned()
    }

    pub fn get_all_definitions(&self) -> Vec<AlarmDefinition> {
        self.definitions.read().values().cloned().collect()
    }

    pub fn remove_definition(&self, id: &str) -> Option<AlarmDefinition> {
        self.definitions.write().remove(id)
    }

    pub fn check_variable(&self, variable_id: &str, value: &Value) -> Vec<AlarmEvent> {
        let f64_value = match value.as_f64() {
            Some(v) => v,
            None => return Vec::new(),
        };

        let definitions = self.definitions.read();
        let mut events = Vec::new();

        for def in definitions.values() {
            if def.variable_id != variable_id || !def.enabled {
                continue;
            }

            let deadband = def.limits.as_ref().map(|l| l.deadband).unwrap_or(0.0);
            let new_state = def.check(f64_value, deadband);
            let current_state = self.active_alarms.read().get(&def.id).copied();

            if let Some(new_state) = new_state {
                if Some(new_state) != current_state {
                    let mut event = AlarmEvent::new(def.id.clone(), new_state, f64_value);
                    
                    if let Some(ref mut active) = self.active_alarms.write().get_mut(&def.id) {
                        if new_state == AlarmState::Inactive && *active != AlarmState::Inactive {
                            event.deactivate();
                        }
                        *active = new_state;
                    } else {
                        self.active_alarms.write().insert(def.id.clone(), new_state);
                    }

                    let _ = self.notifier.send(event.clone());
                    events.push(event);
                }
            } else if current_state.is_some() {
                let mut event = AlarmEvent::new(def.id.clone(), AlarmState::Inactive, f64_value);
                event.deactivate();
                self.active_alarms.write().insert(def.id.clone(), AlarmState::Inactive);
                let _ = self.notifier.send(event.clone());
                events.push(event);
            }
        }

        events
    }

    pub fn get_active_alarms(&self) -> Vec<(String, AlarmState)> {
        self.active_alarms
            .read()
            .iter()
            .filter(|(_, state)| **state != AlarmState::Inactive)
            .map(|(id, state)| (id.clone(), *state))
            .collect()
    }

    pub fn get_alarm_state(&self, alarm_id: &str) -> Option<AlarmState> {
        self.active_alarms.read().get(alarm_id).copied()
    }

    pub fn acknowledge(&self, alarm_id: &str, user_id: &str) -> Option<AlarmEvent> {
        let mut events = self.active_alarms.write();
        if let Some(state) = events.get_mut(alarm_id) {
            if *state == AlarmState::ActiveUnack {
                *state = AlarmState::ActiveAck;
                drop(events);
                
                let def = self.definitions.read().get(alarm_id)?.clone();
                let mut event = AlarmEvent::new(
                    alarm_id.to_string(),
                    AlarmState::ActiveAck,
                    0.0,
                );
                event.acknowledge(user_id.to_string());
                let _ = self.notifier.send(event.clone());
                return Some(event);
            }
        }
        None
    }

    pub fn subscribe(&self) -> broadcast::Receiver<AlarmEvent> {
        self.notifier.subscribe()
    }

    pub fn acknowledge_all(&self, user_id: &str) -> Vec<AlarmEvent> {
        let mut events = Vec::new();
        let mut active = self.active_alarms.write();

        for (alarm_id, state) in active.iter_mut() {
            if *state == AlarmState::ActiveUnack {
                *state = AlarmState::ActiveAck;
                if let Some(def) = self.definitions.read().get(alarm_id) {
                    let mut event = AlarmEvent::new(
                        alarm_id.clone(),
                        AlarmState::ActiveAck,
                        0.0,
                    );
                    event.acknowledge(user_id.to_string());
                    events.push(event);
                }
            }
        }

        drop(active);

        for event in &events {
            let _ = self.notifier.send(event.clone());
        }

        events
    }

    pub fn get_unacknowledged_count(&self) -> usize {
        self.active_alarms
            .read()
            .values()
            .filter(|state| **state == AlarmState::ActiveUnack)
            .count()
    }

    pub fn get_active_count(&self) -> usize {
        self.active_alarms
            .read()
            .values()
            .filter(|state| **state != AlarmState::Inactive)
            .count()
    }

    pub fn initialize(&self, definitions: Vec<AlarmDefinition>) {
        let mut defs = self.definitions.write();
        for def in definitions {
            defs.insert(def.id.clone(), def);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_high_alarm() {
        let engine = AlarmEngine::new();
        
        let def = AlarmDefinition {
            id: "high_temp".into(),
            name: "High Temperature".into(),
            variable_id: "temp".into(),
            alarm_type: AlarmType::High,
            priority: 1,
            message: "Temperature too high".into(),
            limits: Some(AlarmLimits {
                h: Some(80.0),
                deadband: 2.0,
                ..Default::default()
            }),
            enabled: true,
        };

        engine.add_definition(def);

        let events = engine.check_variable("temp", &Value::Real(85.0));
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].state, AlarmState::ActiveUnack);

        let events = engine.check_variable("temp", &Value::Real(75.0));
        assert!(events.is_empty());

        let events = engine.check_variable("temp", &Value::Real(70.0));
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].state, AlarmState::Inactive);
    }
}
