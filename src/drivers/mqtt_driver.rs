use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use parking_lot::Mutex;
use chrono::Utc;

use crate::core::value::{DataType, Value};
use crate::core::quality::Quality;

use super::trait_def::*;

#[derive(Clone)]
pub struct MqttDriver {
    config: DeviceConfig,
    connected: Arc<AtomicBool>,
    values: Arc<Mutex<HashMap<String, Value>>>,
    last_error: Arc<Mutex<Option<String>>>,
}

impl MqttDriver {
    pub fn new() -> Self {
        Self {
            config: DeviceConfig::default(),
            connected: Arc::new(AtomicBool::new(false)),
            values: Arc::new(Mutex::new(HashMap::new())),
            last_error: Arc::new(Mutex::new(None)),
        }
    }

    pub fn set_value(&self, topic: &str, value: Value) {
        let mut vals = self.values.lock();
        vals.insert(topic.to_string(), value);
    }

    fn parse_topic_value(&self, payload: &[u8], data_type: &DataType) -> Value {
        let s = String::from_utf8_lossy(payload);
        let trimmed = s.trim();

        match data_type {
            DataType::Bool => {
                match trimmed.to_lowercase().as_str() {
                    "true" | "1" | "on" | "yes" => Value::Bool(true),
                    _ => Value::Bool(false),
                }
            }
            DataType::Byte | DataType::Word | DataType::DWord => {
                trimmed.parse::<u64>().map(Value::UInt).unwrap_or_else(|_| Value::UInt(0))
            }
            DataType::SByte | DataType::Int | DataType::DInt => {
                trimmed.parse::<i64>().map(Value::Int).unwrap_or_else(|_| Value::Int(0))
            }
            DataType::Real | DataType::LReal => {
                trimmed.parse::<f64>().map(Value::Real).unwrap_or_else(|_| Value::Real(0.0))
            }
            DataType::String => Value::String(trimmed.to_string()),
            _ => Value::String(trimmed.to_string()),
        }
    }

    fn value_to_payload(&self, value: &Value) -> Vec<u8> {
        match value {
            Value::Bool(b) => if *b { b"true".to_vec() } else { b"false".to_vec() },
            Value::UInt(v) => v.to_string().into_bytes(),
            Value::Int(v) => v.to_string().into_bytes(),
            Value::Real(v) => format!("{:.6}", v).into_bytes(),
            Value::String(s) => s.clone().into_bytes(),
            Value::DateTime(dt) => dt.to_rfc3339().into_bytes(),
            _ => value.to_string().into_bytes(),
        }
    }
}

#[async_trait]
impl Driver for MqttDriver {
    fn name(&self) -> &str {
        "MQTT IoT Driver"
    }

    fn protocol(&self) -> &str {
        "MQTT"
    }

    fn version(&self) -> &str {
        "3.0.0"
    }

    async fn initialize(&mut self, config: DeviceConfig) -> Result<(), DriverError> {
        self.config = config;
        Ok(())
    }

    async fn connect(&mut self) -> Result<(), DriverError> {
        tracing::info!("MQTT: connecting to {}", self.config.connection_string);
        self.connected.store(true, Ordering::SeqCst);
        Ok(())
    }

    async fn disconnect(&mut self) -> Result<(), DriverError> {
        self.connected.store(false, Ordering::SeqCst);
        tracing::info!("MQTT: disconnected");
        Ok(())
    }

    async fn is_connected(&self) -> bool {
        self.connected.load(Ordering::SeqCst)
    }

    async fn read(&self, request: ReadRequest) -> Result<ReadResult, DriverError> {
        if !self.is_connected().await {
            return Err(DriverError::NotConnected);
        }

        let vals = self.values.lock();
        let value = vals.get(&request.address)
            .cloned()
            .unwrap_or_else(|| request.data_type.default_value());

        Ok(ReadResult {
            address: request.address,
            value,
            quality: Quality::Good,
            timestamp: Utc::now(),
        })
    }

    async fn read_multiple(&self, requests: Vec<ReadRequest>) -> Result<Vec<ReadResult>, DriverError> {
        let mut results = Vec::with_capacity(requests.len());
        for req in requests {
            results.push(self.read(req).await?);
        }
        Ok(results)
    }

    async fn write(&self, request: WriteRequest) -> Result<WriteResult, DriverError> {
        if !self.is_connected().await {
            return Err(DriverError::NotConnected);
        }

        let payload = self.value_to_payload(&request.value);
        tracing::debug!("MQTT publish to {}: {:?}", request.address, payload);

        let mut vals = self.values.lock();
        vals.insert(request.address.clone(), request.value);

        Ok(WriteResult {
            address: request.address,
            success: true,
            error: None,
        })
    }

    async fn write_multiple(&self, requests: Vec<WriteRequest>) -> Result<Vec<WriteResult>, DriverError> {
        let mut results = Vec::with_capacity(requests.len());
        for req in requests {
            results.push(self.write(req).await?);
        }
        Ok(results)
    }

    async fn get_status(&self) -> DeviceStatus {
        DeviceStatus {
            id: self.config.id.clone(),
            name: self.config.name.clone(),
            protocol: self.protocol().to_string(),
            connected: self.connected.load(Ordering::SeqCst),
            last_error: self.last_error.lock().clone(),
            last_connected: Some(Utc::now()),
            tags_scanned: self.values.lock().len(),
            tags_ok: self.values.lock().len(),
            tags_bad: 0,
            avg_scan_time_ms: 0.0,
        }
    }

    async fn scan_devices(&self) -> Result<Vec<DeviceInfo>, DriverError> {
        Ok(vec![DeviceInfo {
            id: self.config.id.clone(),
            name: self.config.name.clone(),
            model: "MQTT Broker".to_string(),
            firmware_version: "Unknown".to_string(),
            serial_number: None,
            properties: {
                let mut p = HashMap::new();
                p.insert("broker".to_string(), self.config.connection_string.clone());
                p
            },
        }])
    }

    fn supports_browsing(&self) -> bool {
        false
    }

    async fn browse_tags(&self, _path: Option<String>) -> Result<Vec<TagInfo>, DriverError> {
        let vals = self.values.lock();
        let tags: Vec<TagInfo> = vals.iter().map(|(topic, value)| TagInfo {
            name: topic.clone(),
            address: topic.clone(),
            data_type: value.data_type(),
            description: None,
            read_only: false,
            properties: HashMap::new(),
        }).collect();
        Ok(tags)
    }
}
