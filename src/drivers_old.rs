use crate::types::*;
use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

#[async_trait]
pub trait Driver: Send + Sync {
    fn name(&self) -> &str;
    fn protocol(&self) -> &str;
    async fn connect(&mut self) -> Result<(), String>;
    async fn disconnect(&mut self) -> Result<(), String>;
    async fn read(&self, address: &str, data_type: DataType) -> Result<(Value, Quality), String>;
    async fn write(&self, address: &str, value: &Value) -> Result<(), String>;
    fn is_connected(&self) -> bool;
}

pub struct DriverRegistry {
    drivers: HashMap<String, Box<dyn Driver>>,
}

impl DriverRegistry {
    pub fn new() -> Self {
        Self {
            drivers: HashMap::new(),
        }
    }

    pub fn register(&mut self, id: String, driver: Box<dyn Driver>) {
        self.drivers.insert(id, driver);
    }

    pub fn get(&self, id: &str) -> Option<&Box<dyn Driver>> {
        self.drivers.get(id)
    }

    pub fn list(&self) -> Vec<String> {
        self.drivers.keys().cloned().collect()
    }
}

pub struct ModbusDriver {
    host: String,
    port: u16,
    connected: bool,
}

impl ModbusDriver {
    pub fn new(host: String, port: u16) -> Self {
        Self {
            host,
            port,
            connected: false,
        }
    }
}

#[async_trait]
impl Driver for ModbusDriver {
    fn name(&self) -> &str {
        "Modbus TCP Driver"
    }

    fn protocol(&self) -> &str {
        "ModbusTCP"
    }

    async fn connect(&mut self) -> Result<(), String> {
        tracing::info!("Modbus: connecting to {}:{}", self.host, self.port);
        self.connected = true;
        Ok(())
    }

    async fn disconnect(&mut self) -> Result<(), String> {
        self.connected = false;
        Ok(())
    }

    async fn read(&self, address: &str, data_type: DataType) -> Result<(Value, Quality), String> {
        if !self.connected {
            return Ok((data_type.default_value(), Quality::Bad));
        }
        Ok((data_type.default_value(), Quality::Good))
    }

    async fn write(&self, _address: &str, _value: &Value) -> Result<(), String> {
        if !self.connected {
            return Err("Modbus not connected".into());
        }
        Ok(())
    }

    fn is_connected(&self) -> bool {
        self.connected
    }
}

pub struct MqttDriver {
    broker: String,
    port: u16,
    connected: bool,
    values: Arc<Mutex<HashMap<String, Value>>>,
}

impl MqttDriver {
    pub fn new(broker: String, port: u16) -> Self {
        Self {
            broker,
            port,
            connected: false,
            values: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub async fn publish_value(&self, topic: &str, value: Value) {
        let mut vals = self.values.lock().await;
        vals.insert(topic.to_string(), value);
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

    async fn connect(&mut self) -> Result<(), String> {
        tracing::info!("MQTT: connecting to {}:{}", self.broker, self.port);
        self.connected = true;
        Ok(())
    }

    async fn disconnect(&mut self) -> Result<(), String> {
        self.connected = false;
        Ok(())
    }

    async fn read(&self, address: &str, data_type: DataType) -> Result<(Value, Quality), String> {
        if !self.connected {
            return Ok((data_type.default_value(), Quality::Bad));
        }
        let vals = self.values.lock().await;
        let val = vals.get(address)
            .cloned()
            .unwrap_or_else(|| data_type.default_value());
        Ok((val, Quality::Good))
    }

    async fn write(&self, address: &str, value: &Value) -> Result<(), String> {
        let mut vals = self.values.lock().await;
        vals.insert(address.to_string(), value.clone());
        Ok(())
    }

    fn is_connected(&self) -> bool {
        self.connected
    }
}

pub struct OpcUaDriver {
    endpoint: String,
    connected: bool,
}

impl OpcUaDriver {
    pub fn new(endpoint: String) -> Self {
        Self {
            endpoint,
            connected: false,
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

    async fn connect(&mut self) -> Result<(), String> {
        tracing::info!("OPC UA: connecting to {}", self.endpoint);
        self.connected = true;
        Ok(())
    }

    async fn disconnect(&mut self) -> Result<(), String> {
        self.connected = false;
        Ok(())
    }

    async fn read(&self, address: &str, data_type: DataType) -> Result<(Value, Quality), String> {
        if !self.connected {
            return Ok((data_type.default_value(), Quality::Bad));
        }
        Ok((data_type.default_value(), Quality::Good))
    }

    async fn write(&self, _address: &str, _value: &Value) -> Result<(), String> {
        if !self.connected {
            return Err("OPC UA not connected".into());
        }
        Ok(())
    }

    fn is_connected(&self) -> bool {
        self.connected
    }
}

pub struct SiemensS7Driver {
    host: String,
    rack: u16,
    slot: u16,
    connected: bool,
}

impl SiemensS7Driver {
    pub fn new(host: String, rack: u16, slot: u16) -> Self {
        Self {
            host,
            rack,
            slot,
            connected: false,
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

    async fn connect(&mut self) -> Result<(), String> {
        tracing::info!("S7: connecting to {} rack={} slot={}", self.host, self.rack, self.slot);
        self.connected = true;
        Ok(())
    }

    async fn disconnect(&mut self) -> Result<(), String> {
        self.connected = false;
        Ok(())
    }

    async fn read(&self, address: &str, data_type: DataType) -> Result<(Value, Quality), String> {
        if !self.connected {
            return Ok((data_type.default_value(), Quality::Bad));
        }
        Ok((data_type.default_value(), Quality::Good))
    }

    async fn write(&self, _address: &str, _value: &Value) -> Result<(), String> {
        if !self.connected {
            return Err("S7 not connected".into());
        }
        Ok(())
    }

    fn is_connected(&self) -> bool {
        self.connected
    }
}

pub fn create_default_registry() -> DriverRegistry {
    let mut registry = DriverRegistry::new();

    registry.register(
        "simulator".to_string(),
        Box::new(SimulatorDriver::new()),
    );

    registry.register(
        "modbus_main".to_string(),
        Box::new(ModbusDriver::new("192.168.1.100".into(), 502)),
    );

    registry.register(
        "mqtt_broker".to_string(),
        Box::new(MqttDriver::new("localhost".into(), 1883)),
    );

    registry
}

pub struct SimulatorDriver {
    connected: bool,
    time: f64,
}

impl SimulatorDriver {
    pub fn new() -> Self {
        Self {
            connected: true,
            time: 0.0,
        }
    }

    pub fn tick(&mut self, dt: f64) {
        self.time += dt;
    }

    pub fn sim_value(&self, tag: &Tag) -> (Value, Quality) {
        let t = self.time;
        match tag.name.as_str() {
            "Temperature" => {
                let temp = 45.0 + (t * 0.5).sin() * 20.0 + (t * 1.7).cos() * 10.0;
                (Value::Real((temp * 100.0).round() / 100.0), Quality::Good)
            }
            "Pressure" => {
                let press = 10.0 + (t * 1.2).sin() * 5.0 + (t * 0.7).cos() * 2.0;
                (Value::Real((press * 100.0).round() / 100.0), Quality::Good)
            }
            "MotorSpeed" => {
                let speed = 1500.0 + (t * 0.3).sin() * 200.0 + (t * 2.1).cos() * 50.0;
                (Value::Int(speed as i64), Quality::Good)
            }
            "SystemRunning" => {
                (Value::Bool(t.fract() > 0.1), Quality::Good)
            }
            "FlowRate" => {
                let flow = 50.0 + (t * 0.8).sin() * 25.0;
                (Value::Real((flow * 100.0).round() / 100.0), Quality::Good)
            }
            "TankLevel" => {
                let level = 60.0 + (t * 0.4).sin() * 30.0 + (t * 0.3).cos() * 15.0;
                (Value::Real(level.clamp(0.0, 100.0).round()), Quality::Good)
            }
            "ValvePosition" => {
                let pos = 50.0 + (t * 0.6).sin() * 40.0;
                (Value::Real(pos.clamp(0.0, 100.0).round()), Quality::Good)
            }
            "PowerConsumption" => {
                let power = 450.0 + (t * 1.5).sin() * 100.0 + (t * 0.5).cos() * 50.0;
                (Value::Real((power * 10.0).round() / 10.0), Quality::Good)
            }
            _ => (tag.data_type.default_value(), Quality::Good)
        }
    }
}

#[async_trait]
impl Driver for SimulatorDriver {
    fn name(&self) -> &str { "Simulator" }
    fn protocol(&self) -> &str { "Simulator" }

    async fn connect(&mut self) -> Result<(), String> {
        self.connected = true;
        Ok(())
    }

    async fn disconnect(&mut self) -> Result<(), String> {
        self.connected = false;
        Ok(())
    }

    async fn read(&self, address: &str, data_type: DataType) -> Result<(Value, Quality), String> {
        Ok((data_type.default_value(), Quality::Good))
    }

    async fn write(&self, _address: &str, _value: &Value) -> Result<(), String> {
        Ok(())
    }

    fn is_connected(&self) -> bool { self.connected }
}