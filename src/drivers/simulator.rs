use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use parking_lot::Mutex;
use chrono::Utc;
use rand::Rng;

use crate::core::value::{DataType, Value};
use crate::core::quality::Quality;

use super::trait_def::*;

pub struct SimulatorDriver {
    config: DeviceConfig,
    connected: AtomicBool,
    time: Arc<Mutex<f64>>,
    custom_values: Arc<Mutex<HashMap<String, Value>>>,
}

impl SimulatorDriver {
    pub fn new() -> Self {
        Self {
            config: DeviceConfig::default(),
            connected: AtomicBool::new(false),
            time: Arc::new(Mutex::new(0.0)),
            custom_values: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn tick(&self, dt: f64) {
        let mut t = self.time.lock();
        *t += dt;
    }

    pub fn generate_value(&self, address: &str, data_type: &DataType) -> (Value, Quality) {
        let t = *self.time.lock();
        let mut rng = rand::thread_rng();

        match address {
            "sim:temp" | "temperature" => {
                let temp = 45.0 + (t * 0.5).sin() * 20.0 + (t * 1.7).cos() * 10.0 + rng.gen_range(-0.5..0.5);
                (Value::Real((temp * 100.0).round() / 100.0), Quality::Good)
            }
            "sim:press" | "pressure" => {
                let press = 10.0 + (t * 1.2).sin() * 5.0 + (t * 0.7).cos() * 2.0 + rng.gen_range(-0.1..0.1);
                (Value::Real((press * 100.0).round() / 100.0), Quality::Good)
            }
            "sim:speed" | "motor_speed" => {
                let speed = 1500.0 + (t * 0.3).sin() * 200.0 + rng.gen_range(-5.0..5.0);
                (Value::Int(speed as i64), Quality::Good)
            }
            "sim:running" | "system_running" => {
                (Value::Bool(t.fract() > 0.1), Quality::Good)
            }
            "sim:flow" | "flow_rate" => {
                let flow = 50.0 + (t * 0.8).sin() * 25.0 + rng.gen_range(-0.5..0.5);
                (Value::Real((flow * 100.0).round() / 100.0), Quality::Good)
            }
            "sim:tank" | "tank_level" => {
                let level = 60.0 + (t * 0.4).sin() * 30.0 + (t * 0.3).cos() * 15.0;
                (Value::Real(level.clamp(0.0, 100.0).round()), Quality::Good)
            }
            "sim:valve" | "valve_position" => {
                let pos = 50.0 + (t * 0.6).sin() * 40.0;
                (Value::Real(pos.clamp(0.0, 100.0).round()), Quality::Good)
            }
            "sim:power" | "power_consumption" => {
                let power = 450.0 + (t * 1.5).sin() * 100.0 + (t * 0.5).cos() * 50.0;
                (Value::Real((power * 10.0).round() / 10.0), Quality::Good)
            }
            "sim:vibration" | "vibration" => {
                let vib = 2.5 + (t * 2.0).sin() * 1.5 + rng.gen_range(-0.1..0.1);
                (Value::Real((vib * 100.0).round() / 100.0), Quality::Good)
            }
            "sim:ph" | "ph_level" => {
                let ph = 7.0 + (t * 0.2).sin() * 1.5 + rng.gen_range(-0.05..0.05);
                (Value::Real((ph * 100.0).round() / 100.0), Quality::Good)
            }
            "sim:counter" | "production_counter" => {
                let count = (t * 10.0) as i64;
                (Value::UInt(count as u64), Quality::Good)
            }
            _ => {
                let custom = self.custom_values.lock();
                if let Some(val) = custom.get(address) {
                    (val.clone(), Quality::Good)
                } else {
                    match data_type {
                        DataType::Bool => (Value::Bool(rng.gen()), Quality::Good),
                        DataType::Byte | DataType::Word | DataType::DWord => (Value::UInt(rng.gen_range(0..1000)), Quality::Good),
                        DataType::SByte | DataType::Int | DataType::DInt => (Value::Int(rng.gen_range(-500..500)), Quality::Good),
                        DataType::Real | DataType::LReal => (Value::Real(rng.gen_range(0.0..100.0)), Quality::Good),
                        DataType::String => (Value::String("Simulated".to_string()), Quality::Good),
                        _ => (data_type.default_value(), Quality::Good),
                    }
                }
            }
        }
    }

    pub fn set_custom_value(&self, address: &str, value: Value) {
        let mut custom = self.custom_values.lock();
        custom.insert(address.to_string(), value);
    }
}

#[async_trait]
impl Driver for SimulatorDriver {
    fn name(&self) -> &str {
        "RustSCADA Simulator"
    }

    fn protocol(&self) -> &str {
        "Simulator"
    }

    fn version(&self) -> &str {
        "3.0.0"
    }

    async fn initialize(&mut self, config: DeviceConfig) -> Result<(), DriverError> {
        self.config = config;
        Ok(())
    }

    async fn connect(&mut self) -> Result<(), DriverError> {
        self.connected.store(true, Ordering::SeqCst);
        tracing::info!("Simulator driver connected");
        Ok(())
    }

    async fn disconnect(&mut self) -> Result<(), DriverError> {
        self.connected.store(false, Ordering::SeqCst);
        tracing::info!("Simulator driver disconnected");
        Ok(())
    }

    async fn is_connected(&self) -> bool {
        self.connected.load(Ordering::SeqCst)
    }

    async fn read(&self, request: ReadRequest) -> Result<ReadResult, DriverError> {
        if !self.is_connected().await {
            return Err(DriverError::NotConnected);
        }

        let (value, quality) = self.generate_value(&request.address, &request.data_type);

        Ok(ReadResult {
            address: request.address,
            value,
            quality,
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

        self.set_custom_value(&request.address, request.value.clone());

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
            last_error: None,
            last_connected: Some(Utc::now()),
            tags_scanned: 0,
            tags_ok: 0,
            tags_bad: 0,
            avg_scan_time_ms: 0.0,
        }
    }

    async fn scan_devices(&self) -> Result<Vec<DeviceInfo>, DriverError> {
        Ok(vec![DeviceInfo {
            id: "sim_device_1".to_string(),
            name: "Simulation Device".to_string(),
            model: "RustSCADA-SIM-v3".to_string(),
            firmware_version: "3.0.0".to_string(),
            serial_number: Some("SIM-001".to_string()),
            properties: HashMap::new(),
        }])
    }

    fn supports_browsing(&self) -> bool {
        true
    }

    async fn browse_tags(&self, _path: Option<String>) -> Result<Vec<TagInfo>, DriverError> {
        let tags = vec![
            TagInfo {
                name: "Temperature".to_string(),
                address: "sim:temp".to_string(),
                data_type: DataType::Real,
                description: Some("Process Temperature".to_string()),
                read_only: false,
                properties: HashMap::new(),
            },
            TagInfo {
                name: "Pressure".to_string(),
                address: "sim:press".to_string(),
                data_type: DataType::Real,
                description: Some("Process Pressure".to_string()),
                read_only: false,
                properties: HashMap::new(),
            },
            TagInfo {
                name: "MotorSpeed".to_string(),
                address: "sim:speed".to_string(),
                data_type: DataType::DInt,
                description: Some("Motor Speed RPM".to_string()),
                read_only: false,
                properties: HashMap::new(),
            },
            TagInfo {
                name: "SystemRunning".to_string(),
                address: "sim:running".to_string(),
                data_type: DataType::Bool,
                description: Some("System Status".to_string()),
                read_only: false,
                properties: HashMap::new(),
            },
            TagInfo {
                name: "FlowRate".to_string(),
                address: "sim:flow".to_string(),
                data_type: DataType::Real,
                description: Some("Flow Rate".to_string()),
                read_only: false,
                properties: HashMap::new(),
            },
            TagInfo {
                name: "TankLevel".to_string(),
                address: "sim:tank".to_string(),
                data_type: DataType::Real,
                description: Some("Tank Level".to_string()),
                read_only: false,
                properties: HashMap::new(),
            },
            TagInfo {
                name: "ValvePosition".to_string(),
                address: "sim:valve".to_string(),
                data_type: DataType::Real,
                description: Some("Valve Position".to_string()),
                read_only: false,
                properties: HashMap::new(),
            },
            TagInfo {
                name: "PowerConsumption".to_string(),
                address: "sim:power".to_string(),
                data_type: DataType::Real,
                description: Some("Power Consumption".to_string()),
                read_only: false,
                properties: HashMap::new(),
            },
        ];
        Ok(tags)
    }
}
