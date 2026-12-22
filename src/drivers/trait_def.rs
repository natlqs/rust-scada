use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::core::value::{DataType, Value};
use crate::core::quality::Quality;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceConfig {
    pub id: String,
    pub name: String,
    pub protocol: String,
    pub enabled: bool,
    pub connection_string: String,
    pub properties: HashMap<String, String>,
    pub scan_rate_ms: u32,
    pub timeout_ms: u32,
    pub retry_count: u32,
    pub auto_reconnect: bool,
}

impl Default for DeviceConfig {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            protocol: String::new(),
            enabled: true,
            connection_string: String::new(),
            properties: HashMap::new(),
            scan_rate_ms: 1000,
            timeout_ms: 5000,
            retry_count: 3,
            auto_reconnect: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceStatus {
    pub id: String,
    pub name: String,
    pub protocol: String,
    pub connected: bool,
    pub last_error: Option<String>,
    pub last_connected: Option<chrono::DateTime<chrono::Utc>>,
    pub tags_scanned: usize,
    pub tags_ok: usize,
    pub tags_bad: usize,
    pub avg_scan_time_ms: f64,
}

#[derive(Debug, Clone)]
pub struct ReadRequest {
    pub address: String,
    pub data_type: DataType,
    pub count: Option<usize>,
}

#[derive(Debug, Clone)]
pub struct ReadResult {
    pub address: String,
    pub value: Value,
    pub quality: Quality,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone)]
pub struct WriteRequest {
    pub address: String,
    pub value: Value,
    pub data_type: DataType,
}

#[derive(Debug, Clone)]
pub struct WriteResult {
    pub address: String,
    pub success: bool,
    pub error: Option<String>,
}

#[async_trait]
pub trait Driver: Send + Sync {
    fn name(&self) -> &str;
    fn protocol(&self) -> &str;
    fn version(&self) -> &str;

    async fn initialize(&mut self, config: DeviceConfig) -> Result<(), DriverError>;
    async fn connect(&mut self) -> Result<(), DriverError>;
    async fn disconnect(&mut self) -> Result<(), DriverError>;
    async fn is_connected(&self) -> bool;

    async fn read(&self, request: ReadRequest) -> Result<ReadResult, DriverError>;
    async fn read_multiple(&self, requests: Vec<ReadRequest>) -> Result<Vec<ReadResult>, DriverError>;
    async fn write(&self, request: WriteRequest) -> Result<WriteResult, DriverError>;
    async fn write_multiple(&self, requests: Vec<WriteRequest>) -> Result<Vec<WriteResult>, DriverError>;

    async fn get_status(&self) -> DeviceStatus;
    async fn scan_devices(&self) -> Result<Vec<DeviceInfo>, DriverError>;

    fn supports_browsing(&self) -> bool;
    async fn browse_tags(&self, path: Option<String>) -> Result<Vec<TagInfo>, DriverError>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub id: String,
    pub name: String,
    pub model: String,
    pub firmware_version: String,
    pub serial_number: Option<String>,
    pub properties: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagInfo {
    pub name: String,
    pub address: String,
    pub data_type: DataType,
    pub description: Option<String>,
    pub read_only: bool,
    pub properties: HashMap<String, String>,
}

#[derive(Debug, thiserror::Error, Clone)]
pub enum DriverError {
    #[error("Not connected to device")]
    NotConnected,
    #[error("Connection failed: {0}")]
    ConnectionFailed(String),
    #[error("Read failed: {0}")]
    ReadFailed(String),
    #[error("Write failed: {0}")]
    WriteFailed(String),
    #[error("Invalid address: {0}")]
    InvalidAddress(String),
    #[error("Invalid data type: {0}")]
    InvalidDataType(String),
    #[error("Timeout")]
    Timeout,
    #[error("Protocol error: {0}")]
    ProtocolError(String),
    #[error("Not supported: {0}")]
    NotSupported(String),
    #[error("Configuration error: {0}")]
    ConfigError(String),
    #[error("Device error: {0}")]
    DeviceError(String),
}

pub type DriverResult<T> = Result<T, DriverError>;
