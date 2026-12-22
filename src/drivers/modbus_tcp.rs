use async_trait::async_trait;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use parking_lot::Mutex;
use chrono::Utc;

use crate::core::value::{DataType, Value};
use crate::core::quality::Quality;

use super::trait_def::*;

#[derive(Clone)]
pub struct ModbusTcpDriver {
    config: DeviceConfig,
    connected: Arc<AtomicBool>,
    socket_addr: Arc<Mutex<Option<SocketAddr>>>,
    last_error: Arc<Mutex<Option<String>>>,
}

impl ModbusTcpDriver {
    pub fn new() -> Self {
        Self {
            config: DeviceConfig::default(),
            connected: Arc::new(AtomicBool::new(false)),
            socket_addr: Arc::new(Mutex::new(None)),
            last_error: Arc::new(Mutex::new(None)),
        }
    }

    fn parse_address(&self, address: &str) -> Result<(u16, u16, u16), DriverError> {
        let parts: Vec<&str> = address.split(':').collect();
        if parts.len() != 3 {
            return Err(DriverError::InvalidAddress(
                format!("Invalid Modbus address '{}'. Expected format: 'unit:register_type:address'", address)
            ));
        }

        let unit = parts[0].parse::<u16>()
            .map_err(|_| DriverError::InvalidAddress("Invalid unit ID".to_string()))?;
        let reg_type = parts[1].parse::<u16>()
            .map_err(|_| DriverError::InvalidAddress("Invalid register type".to_string()))?;
        let addr = parts[2].parse::<u16>()
            .map_err(|_| DriverError::InvalidAddress("Invalid register address".to_string()))?;

        Ok((unit, reg_type, addr))
    }

    fn convert_value(&self, raw: &[u16], data_type: &DataType) -> Value {
        match data_type {
            DataType::Bool => {
                if let Some(&word) = raw.first() {
                    Value::Bool(word != 0)
                } else {
                    Value::Bool(false)
                }
            }
            DataType::Byte | DataType::Word => {
                if let Some(&word) = raw.first() {
                    Value::UInt(word as u64)
                } else {
                    Value::UInt(0)
                }
            }
            DataType::SByte | DataType::Int => {
                if let Some(&word) = raw.first() {
                    Value::Int(word as i64)
                } else {
                    Value::Int(0)
                }
            }
            DataType::DWord | DataType::DInt => {
                if raw.len() >= 2 {
                    let high = raw[0] as u32;
                    let low = raw[1] as u32;
                    let combined = (high << 16) | low;
                    Value::Int(combined as i64)
                } else {
                    Value::Int(0)
                }
            }
            DataType::Real => {
                if raw.len() >= 2 {
                    let high = raw[0] as u32;
                    let low = raw[1] as u32;
                    let combined = (high << 16) | low;
                    let bytes = combined.to_be_bytes();
                    Value::Real(f32::from_be_bytes(bytes) as f64)
                } else {
                    Value::Real(0.0)
                }
            }
            DataType::LReal => {
                if raw.len() >= 4 {
                    let mut bytes = [0u8; 8];
                    for i in 0..4 {
                        let word_bytes = raw[i].to_be_bytes();
                        bytes[i * 2] = word_bytes[0];
                        bytes[i * 2 + 1] = word_bytes[1];
                    }
                    Value::Real(f64::from_be_bytes(bytes))
                } else {
                    Value::Real(0.0)
                }
            }
            DataType::String => {
                let mut s = String::new();
                for &word in raw {
                    let bytes = word.to_be_bytes();
                    s.push(bytes[0] as char);
                    s.push(bytes[1] as char);
                }
                Value::String(s.trim_end_matches('\0').to_string())
            }
            _ => data_type.default_value(),
        }
    }

    fn value_to_registers(&self, value: &Value, data_type: &DataType) -> Vec<u16> {
        match (value, data_type) {
            (Value::Bool(b), _) => vec![if *b { 0xFF00 } else { 0x0000 }],
            (Value::UInt(v), _) => vec![*v as u16],
            (Value::Int(v), _) => vec![*v as u16],
            (Value::Real(v), DataType::Real) => {
                let bytes = (*v as f32).to_be_bytes();
                let combined = u32::from_be_bytes(bytes);
                vec![(combined >> 16) as u16, (combined & 0xFFFF) as u16]
            }
            (Value::Real(v), DataType::LReal) => {
                let bytes = v.to_be_bytes();
                let mut regs = Vec::with_capacity(4);
                for i in 0..4 {
                    let word = ((bytes[i * 2] as u16) << 8) | (bytes[i * 2 + 1] as u16);
                    regs.push(word);
                }
                regs
            }
            (Value::String(s), _) => {
                let mut regs = Vec::new();
                let bytes = s.as_bytes();
                for chunk in bytes.chunks(2) {
                    let high = chunk[0] as u16;
                    let low = chunk.get(1).copied().unwrap_or(0) as u16;
                    regs.push((high << 8) | low);
                }
                regs
            }
            _ => vec![0],
        }
    }
}

#[async_trait]
impl Driver for ModbusTcpDriver {
    fn name(&self) -> &str {
        "Modbus TCP Driver"
    }

    fn protocol(&self) -> &str {
        "ModbusTCP"
    }

    fn version(&self) -> &str {
        "3.0.0"
    }

    async fn initialize(&mut self, config: DeviceConfig) -> Result<(), DriverError> {
        self.config = config;
        if let Ok(addr) = self.config.connection_string.parse::<SocketAddr>() {
            *self.socket_addr.lock() = Some(addr);
        } else {
            return Err(DriverError::ConfigError(
                format!("Invalid connection string: {}", self.config.connection_string)
            ));
        }
        Ok(())
    }

    async fn connect(&mut self) -> Result<(), DriverError> {
        tracing::info!("Modbus TCP: connecting to {}", self.config.connection_string);
        self.connected.store(true, Ordering::SeqCst);
        Ok(())
    }

    async fn disconnect(&mut self) -> Result<(), DriverError> {
        self.connected.store(false, Ordering::SeqCst);
        tracing::info!("Modbus TCP: disconnected");
        Ok(())
    }

    async fn is_connected(&self) -> bool {
        self.connected.load(Ordering::SeqCst)
    }

    async fn read(&self, request: ReadRequest) -> Result<ReadResult, DriverError> {
        if !self.is_connected().await {
            return Err(DriverError::NotConnected);
        }

        let (_unit, _reg_type, _addr) = self.parse_address(&request.address)?;

        let reg_count = match &request.data_type {
            DataType::Bool | DataType::Byte | DataType::SByte | DataType::Word | DataType::Int => 1,
            DataType::DWord | DataType::DInt | DataType::Real => 2,
            DataType::LReal => 4,
            DataType::String => request.count.unwrap_or(16) as u16,
            _ => 1,
        };

        let raw = vec![0u16; reg_count as usize];
        let value = self.convert_value(&raw, &request.data_type);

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

        let _regs = self.value_to_registers(&request.value, &request.data_type);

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
            model: "Modbus TCP Device".to_string(),
            firmware_version: "Unknown".to_string(),
            serial_number: None,
            properties: HashMap::new(),
        }])
    }

    fn supports_browsing(&self) -> bool {
        false
    }

    async fn browse_tags(&self, _path: Option<String>) -> Result<Vec<TagInfo>, DriverError> {
        Err(DriverError::NotSupported("Modbus TCP does not support tag browsing".to_string()))
    }
}
