pub mod driver;
pub mod modbus_tcp;
pub mod simulator;

pub use driver::*;
pub use modbus_tcp::*;
pub use simulator::*;

use crate::data::variable::{DataType, Quality, Value};
use async_trait::async_trait;
use std::pin::Pin;
use std::sync::Arc;
use tokio::sync::RwLock;

#[async_trait]
pub trait CommunicationDriver: Send + Sync {
    fn name(&self) -> &str;
    fn is_connected(&self) -> bool;
    async fn connect(&self) -> crate::error::Result<()>;
    async fn disconnect(&self) -> crate::error::Result<()>;
    async fn read(&self, address: &str, data_type: DataType) -> crate::error::Result<Value>;
    async fn write(&self, address: &str, value: &Value) -> crate::error::Result<()>;
}

#[derive(Debug, Clone)]
pub struct DeviceConfig {
    pub id: String,
    pub name: String,
    pub protocol: String,
    pub address: Option<String>,
    pub enabled: bool,
    pub default_scan_rate_ms: u32,
    pub config: Option<serde_json::Value>,
}

impl DeviceConfig {
    pub fn simulator(id: &str, name: &str) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
            protocol: "simulator".to_string(),
            address: None,
            enabled: true,
            default_scan_rate_ms: 1000,
            config: None,
        }
    }

    pub fn modbus_tcp(id: &str, name: &str, address: &str) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
            protocol: "modbus_tcp".to_string(),
            address: Some(address.to_string()),
            enabled: true,
            default_scan_rate_ms: 1000,
            config: None,
        }
    }
}

pub struct DriverManager {
    drivers: std::collections::HashMap<String, Arc<dyn CommunicationDriver>>,
    devices: std::collections::HashMap<String, DeviceConfig>,
}

impl Default for DriverManager {
    fn default() -> Self {
        Self::new()
    }
}

impl DriverManager {
    pub fn new() -> Self {
        Self {
            drivers: std::collections::HashMap::new(),
            devices: std::collections::HashMap::new(),
        }
    }

    pub fn register_driver(&mut self, protocol: &str, driver: Arc<dyn CommunicationDriver>) {
        self.drivers.insert(protocol.to_string(), driver);
    }

    pub fn add_device(&mut self, config: DeviceConfig) {
        self.devices.insert(config.id.clone(), config);
    }

    pub fn get_driver(&self, protocol: &str) -> Option<Arc<dyn CommunicationDriver>> {
        self.drivers.get(protocol).cloned()
    }

    pub fn get_device(&self, device_id: &str) -> Option<&DeviceConfig> {
        self.devices.get(device_id)
    }

    pub fn get_all_devices(&self) -> Vec<&DeviceConfig> {
        self.devices.values().collect()
    }

    pub fn get_protocols(&self) -> Vec<String> {
        self.drivers.keys().cloned().collect()
    }

    pub async fn connect_device(&self, device_id: &str) -> crate::error::Result<()> {
        let device = self
            .devices
            .get(device_id)
            .ok_or_else(|| crate::error::Error::Configuration(format!("Device not found: {}", device_id)))?;

        if !device.enabled {
            return Ok(());
        }

        let driver = self
            .get_driver(&device.protocol)
            .ok_or_else(|| crate::error::Error::Configuration(format!("No driver for protocol: {}", device.protocol)))?;

        driver.connect().await
    }

    pub async fn connect_all(&self) -> crate::error::Result<()> {
        for device in self.devices.values() {
            if device.enabled {
                if let Some(driver) = self.get_driver(&device.protocol) {
                    if let Err(e) = driver.connect().await {
                        tracing::warn!("Failed to connect device {}: {}", device.id, e);
                    }
                }
            }
        }
        Ok(())
    }

    pub async fn disconnect_all(&self) -> crate::error::Result<()> {
        for driver in self.drivers.values() {
            if driver.is_connected() {
                let _ = driver.disconnect().await;
            }
        }
        Ok(())
    }
}
