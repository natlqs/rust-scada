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
pub struct OpcUaDriver {
    config: DeviceConfig,
    connected: Arc<AtomicBool>,
    endpoint_url: Arc<Mutex<String>>,
    last_error: Arc<Mutex<Option<String>>>,
    session: Arc<Mutex<Option<String>>>,
}

impl OpcUaDriver {
    pub fn new() -> Self {
        Self {
            config: DeviceConfig::default(),
            connected: Arc::new(AtomicBool::new(false)),
            endpoint_url: Arc::new(Mutex::new(String::new())),
            last_error: Arc::new(Mutex::new(None)),
            session: Arc::new(Mutex::new(None)),
        }
    }

    fn convert_opcua_value(&self, variant_type: &str, value: &str) -> Value {
        match variant_type {
            "Boolean" => Value::Bool(value.parse().unwrap_or(false)),
            "SByte" => Value::Int(value.parse::<i8>().unwrap_or(0) as i64),
            "Byte" => Value::UInt(value.parse::<u8>().unwrap_or(0) as u64),
            "Int16" => Value::Int(value.parse::<i16>().unwrap_or(0) as i64),
            "UInt16" => Value::UInt(value.parse::<u16>().unwrap_or(0) as u64),
            "Int32" => Value::Int(value.parse::<i32>().unwrap_or(0) as i64),
            "UInt32" => Value::UInt(value.parse::<u32>().unwrap_or(0) as u64),
            "Int64" => Value::Int(value.parse::<i64>().unwrap_or(0)),
            "UInt64" => Value::UInt(value.parse::<u64>().unwrap_or(0)),
            "Float" => Value::Real(value.parse::<f32>().unwrap_or(0.0) as f64),
            "Double" => Value::Real(value.parse::<f64>().unwrap_or(0.0)),
            "String" => Value::String(value.to_string()),
            "DateTime" => {
                if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(value) {
                    Value::DateTime(dt.with_timezone(&chrono::Utc))
                } else {
                    Value::DateTime(Utc::now())
                }
            }
            _ => Value::String(value.to_string()),
        }
    }

    fn data_type_to_opcua(&self, data_type: &DataType) -> &'static str {
        match data_type {
            DataType::Bool => "Boolean",
            DataType::SByte => "SByte",
            DataType::Byte => "Byte",
            DataType::Int => "Int16",
            DataType::Word => "UInt16",
            DataType::DInt => "Int32",
            DataType::DWord => "UInt32",
            DataType::Real => "Float",
            DataType::LReal => "Double",
            DataType::String => "String",
            DataType::DateTime => "DateTime",
            _ => "Variant",
        }
    }
}

#[async_trait]
impl Driver for OpcUaDriver {
    fn name(&self) -> &str {
        "OPC UA Driver"
    }

    fn protocol(&self) -> &str {
        "OPCUA"
    }

    fn version(&self) -> &str {
        "3.0.0"
    }

    async fn initialize(&mut self, config: DeviceConfig) -> Result<(), DriverError> {
        self.config = config;
        *self.endpoint_url.lock() = self.config.connection_string.clone();
        Ok(())
    }

    async fn connect(&mut self) -> Result<(), DriverError> {
        tracing::info!("OPC UA: connecting to {}", self.config.connection_string);
        self.connected.store(true, Ordering::SeqCst);
        *self.session.lock() = Some("session_1".to_string());
        Ok(())
    }

    async fn disconnect(&mut self) -> Result<(), DriverError> {
        self.connected.store(false, Ordering::SeqCst);
        *self.session.lock() = None;
        tracing::info!("OPC UA: disconnected");
        Ok(())
    }

    async fn is_connected(&self) -> bool {
        self.connected.load(Ordering::SeqCst)
    }

    async fn read(&self, request: ReadRequest) -> Result<ReadResult, DriverError> {
        if !self.is_connected().await {
            return Err(DriverError::NotConnected);
        }

        let node_id = &request.address;
        tracing::debug!("OPC UA: reading node {}", node_id);

        let value = request.data_type.default_value();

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

        tracing::debug!("OPC UA: writing to node {}", request.address);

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
            tags_scanned: 0,
            tags_ok: 0,
            tags_bad: 0,
            avg_scan_time_ms: 0.0,
        }
    }

    async fn scan_devices(&self) -> Result<Vec<DeviceInfo>, DriverError> {
        Ok(vec![DeviceInfo {
            id: self.config.id.clone(),
            name: self.config.name.clone(),
            model: "OPC UA Server".to_string(),
            firmware_version: "Unknown".to_string(),
            serial_number: None,
            properties: {
                let mut p = HashMap::new();
                p.insert("endpoint".to_string(), self.config.connection_string.clone());
                p
            },
        }])
    }

    fn supports_browsing(&self) -> bool {
        true
    }

    async fn browse_tags(&self, path: Option<String>) -> Result<Vec<TagInfo>, DriverError> {
        let base_path = path.unwrap_or_else(|| "Objects".to_string());

        let tags = vec![
            TagInfo {
                name: "ServerStatus".to_string(),
                address: format!("{}/Server/ServerStatus", base_path),
                data_type: DataType::String,
                description: Some("Server Status".to_string()),
                read_only: true,
                properties: HashMap::new(),
            },
            TagInfo {
                name: "CurrentTime".to_string(),
                address: format!("{}/Server/CurrentTime", base_path),
                data_type: DataType::DateTime,
                description: Some("Server Current Time".to_string()),
                read_only: true,
                properties: HashMap::new(),
            },
        ];

        Ok(tags)
    }
}
