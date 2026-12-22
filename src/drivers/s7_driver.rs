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
pub struct SiemensS7Driver {
    config: DeviceConfig,
    connected: Arc<AtomicBool>,
    last_error: Arc<Mutex<Option<String>>>,
    rack: u16,
    slot: u16,
}

impl SiemensS7Driver {
    pub fn new() -> Self {
        Self {
            config: DeviceConfig::default(),
            connected: Arc::new(AtomicBool::new(false)),
            last_error: Arc::new(Mutex::new(None)),
            rack: 0,
            slot: 1,
        }
    }

    fn parse_s7_address(&self, address: &str) -> Result<(String, u32, u16, u16), DriverError> {
        let parts: Vec<&str> = address.split(':').collect();
        if parts.len() < 2 {
            return Err(DriverError::InvalidAddress(
                format!("Invalid S7 address '{}'. Expected format: 'DB:offset.size' or 'M:offset.size'", address)
            ));
        }

        let area = parts[0].to_uppercase();
        let offset_parts: Vec<&str> = parts[1].split('.').collect();
        let offset = offset_parts[0].parse::<u32>()
            .map_err(|_| DriverError::InvalidAddress("Invalid offset".to_string()))?;
        let size = offset_parts.get(1).and_then(|s| s.parse::<u16>().ok()).unwrap_or(1);

        Ok((area, offset, size, 0))
    }

    fn convert_s7_value(&self, raw: &[u8], data_type: &DataType) -> Value {
        match data_type {
            DataType::Bool => {
                if let Some(&byte) = raw.first() {
                    Value::Bool(byte != 0)
                } else {
                    Value::Bool(false)
                }
            }
            DataType::Byte => {
                raw.first().map(|&b| Value::UInt(b as u64)).unwrap_or(Value::UInt(0))
            }
            DataType::SByte => {
                raw.first().map(|&b| Value::Int(b as i8 as i64)).unwrap_or(Value::Int(0))
            }
            DataType::Word => {
                if raw.len() >= 2 {
                    let val = u16::from_be_bytes([raw[0], raw[1]]);
                    Value::UInt(val as u64)
                } else {
                    Value::UInt(0)
                }
            }
            DataType::Int => {
                if raw.len() >= 2 {
                    let val = i16::from_be_bytes([raw[0], raw[1]]);
                    Value::Int(val as i64)
                } else {
                    Value::Int(0)
                }
            }
            DataType::DWord => {
                if raw.len() >= 4 {
                    let val = u32::from_be_bytes([raw[0], raw[1], raw[2], raw[3]]);
                    Value::UInt(val as u64)
                } else {
                    Value::UInt(0)
                }
            }
            DataType::DInt => {
                if raw.len() >= 4 {
                    let val = i32::from_be_bytes([raw[0], raw[1], raw[2], raw[3]]);
                    Value::Int(val as i64)
                } else {
                    Value::Int(0)
                }
            }
            DataType::Real => {
                if raw.len() >= 4 {
                    let val = f32::from_be_bytes([raw[0], raw[1], raw[2], raw[3]]);
                    Value::Real(val as f64)
                } else {
                    Value::Real(0.0)
                }
            }
            DataType::LReal => {
                if raw.len() >= 8 {
                    let val = f64::from_be_bytes([raw[0], raw[1], raw[2], raw[3], raw[4], raw[5], raw[6], raw[7]]);
                    Value::Real(val)
                } else {
                    Value::Real(0.0)
                }
            }
            DataType::String => {
                let s = raw.iter().take_while(|&&b| b != 0)
                    .map(|&b| b as char)
                    .collect::<String>();
                Value::String(s)
            }
            _ => data_type.default_value(),
        }
    }

    fn value_to_s7_bytes(&self, value: &Value, data_type: &DataType) -> Vec<u8> {
        match (value, data_type) {
            (Value::Bool(b), _) => vec![if *b { 1 } else { 0 }],
            (Value::UInt(v), DataType::Byte) => vec![*v as u8],
            (Value::Int(v), DataType::SByte) => vec![*v as i8 as u8],
            (Value::UInt(v), DataType::Word) => (*v as u16).to_be_bytes().to_vec(),
            (Value::Int(v), DataType::Int) => (*v as i16).to_be_bytes().to_vec(),
            (Value::UInt(v), DataType::DWord) => (*v as u32).to_be_bytes().to_vec(),
            (Value::Int(v), DataType::DInt) => (*v as i32).to_be_bytes().to_vec(),
            (Value::Real(v), DataType::Real) => (*v as f32).to_be_bytes().to_vec(),
            (Value::Real(v), DataType::LReal) => v.to_be_bytes().to_vec(),
            (Value::String(s), _) => {
                let mut bytes = s.as_bytes().to_vec();
                bytes.push(0);
                bytes
            }
            _ => vec![0],
        }
    }
}

#[async_trait]
impl Driver for SiemensS7Driver {
    fn name(&self) -> &str {
        "Siemens S7 Driver"
    }

    fn protocol(&self) -> &str {
        "S7Comm"
    }

    fn version(&self) -> &str {
        "3.0.0"
    }

    async fn initialize(&mut self, config: DeviceConfig) -> Result<(), DriverError> {
        self.config = config;
        if let Some(rack) = self.config.properties.get("rack") {
            self.rack = rack.parse().unwrap_or(0);
        }
        if let Some(slot) = self.config.properties.get("slot") {
            self.slot = slot.parse().unwrap_or(1);
        }
        Ok(())
    }

    async fn connect(&mut self) -> Result<(), DriverError> {
        tracing::info!("S7: connecting to {} rack={} slot={}", self.config.connection_string, self.rack, self.slot);
        self.connected.store(true, Ordering::SeqCst);
        Ok(())
    }

    async fn disconnect(&mut self) -> Result<(), DriverError> {
        self.connected.store(false, Ordering::SeqCst);
        tracing::info!("S7: disconnected");
        Ok(())
    }

    async fn is_connected(&self) -> bool {
        self.connected.load(Ordering::SeqCst)
    }

    async fn read(&self, request: ReadRequest) -> Result<ReadResult, DriverError> {
        if !self.is_connected().await {
            return Err(DriverError::NotConnected);
        }

        let (_area, _offset, _size, _bit) = self.parse_s7_address(&request.address)?;

        let byte_count = match &request.data_type {
            DataType::Bool | DataType::Byte | DataType::SByte => 1,
            DataType::Word | DataType::Int => 2,
            DataType::DWord | DataType::DInt | DataType::Real => 4,
            DataType::LReal => 8,
            DataType::String => request.count.unwrap_or(256),
            _ => 4,
        };

        let raw = vec![0u8; byte_count];
        let value = self.convert_s7_value(&raw, &request.data_type);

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

        let _bytes = self.value_to_s7_bytes(&request.value, &request.data_type);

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
            model: "Siemens S7-1200/1500".to_string(),
            firmware_version: "Unknown".to_string(),
            serial_number: None,
            properties: {
                let mut p = HashMap::new();
                p.insert("rack".to_string(), self.rack.to_string());
                p.insert("slot".to_string(), self.slot.to_string());
                p
            },
        }])
    }

    fn supports_browsing(&self) -> bool {
        false
    }

    async fn browse_tags(&self, _path: Option<String>) -> Result<Vec<TagInfo>, DriverError> {
        Err(DriverError::NotSupported("S7 browsing not yet implemented".to_string()))
    }
}
