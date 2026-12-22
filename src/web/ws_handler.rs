use crate::data::{ProcessVariable, Quality, Value};
use crate::error::{Error, Result};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::{broadcast, mpsc};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum WsMessage {
    #[serde(rename = "subscribe")]
    Subscribe { variable_ids: Vec<String> },
    #[serde(rename = "unsubscribe")]
    Unsubscribe { variable_ids: Vec<String> },
    #[serde(rename = "write")]
    Write { variable_id: String, value: serde_json::Value },
    #[serde(rename = "ping")]
    Ping,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum WsResponse {
    #[serde(rename = "subscribed")]
    Subscribed { variable_ids: Vec<String> },
    #[serde(rename = "unsubscribed")]
    Unsubscribed { variable_ids: Vec<String> },
    #[serde(rename = "variable_update")]
    VariableUpdate {
        variable_id: String,
        value: serde_json::Value,
        quality: String,
        timestamp: String,
    },
    #[serde(rename = "alarm_update")]
    AlarmUpdate {
        alarm_id: String,
        state: String,
        value: serde_json::Value,
        timestamp: String,
    },
    #[serde(rename = "write_result")]
    WriteResult {
        variable_id: String,
        success: bool,
        error: Option<String>,
    },
    #[serde(rename = "pong")]
    Pong,
    #[serde(rename = "error")]
    Error { message: String },
}

pub struct WebSocketSession {
    pub id: uuid::Uuid,
    pub subscribed_variables: std::collections::HashSet<String>,
    pub tx: mpsc::Sender<String>,
}

impl WebSocketSession {
    pub fn new(tx: mpsc::Sender<String>) -> Self {
        Self {
            id: uuid::Uuid::new_v4(),
            subscribed_variables: std::collections::HashSet::new(),
            tx,
        }
    }

    pub async fn send(&self, response: &WsResponse) {
        if let Ok(json) = serde_json::to_string(response) {
            let _ = self.tx.send(json).await;
        }
    }
}

pub struct WebSocketManager {
    sessions: parking_lot::RwLock<std::collections::HashMap<uuid::Uuid, Arc<WebSocketSession>>>,
    broadcast_tx: broadcast::Sender<String>,
}

impl Default for WebSocketManager {
    fn default() -> Self {
        Self::new()
    }
}

impl WebSocketManager {
    pub fn new() -> Self {
        let (broadcast_tx, _) = broadcast::channel(1024);
        Self {
            sessions: parking_lot::RwLock::new(std::collections::HashMap::new()),
            broadcast_tx,
        }
    }

    pub fn add_session(&self, session: Arc<WebSocketSession>) {
        self.sessions.write().insert(session.id, session);
    }

    pub fn remove_session(&self, id: uuid::Uuid) {
        self.sessions.write().remove(&id);
    }

    pub fn get_session(&self, id: uuid::Uuid) -> Option<Arc<WebSocketSession>> {
        self.sessions.read().get(&id).cloned()
    }

    pub fn subscribe(&self, session_id: uuid::Uuid, variable_ids: Vec<String>) {
        if let Some(session) = self.sessions.read().get(&session_id) {
            for var_id in variable_ids {
                session.subscribed_variables.insert(var_id);
            }
        }
    }

    pub fn unsubscribe(&self, session_id: uuid::Uuid, variable_ids: Vec<String>) {
        if let Some(session) = self.sessions.read().get(&session_id) {
            for var_id in variable_ids {
                session.subscribed_variables.remove(&var_id);
            }
        }
    }

    pub fn broadcast_variable_update(&self, variable_id: &str, value: &Value, quality: Quality) {
        let response = WsResponse::VariableUpdate {
            variable_id: variable_id.to_string(),
            value: value_to_json(value),
            quality: format!("{:?}", quality),
            timestamp: chrono::Utc::now().to_rfc3339(),
        };

        if let Ok(json) = serde_json::to_string(&response) {
            let _ = self.broadcast_tx.send(json);
        }
    }

    pub fn session_count(&self) -> usize {
        self.sessions.read().len()
    }
}

fn value_to_json(value: &Value) -> serde_json::Value {
    match value {
        Value::Bool(b) => serde_json::json!({ "type": "BOOL", "value": b }),
        Value::Int(i) => serde_json::json!({ "type": "INT", "value": i }),
        Value::Real(r) => serde_json::json!({ "type": "REAL", "value": r }),
        Value::String(s) => serde_json::json!({ "type": "STRING", "value": s }),
    }
}
