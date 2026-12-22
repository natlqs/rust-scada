use crate::data::variable::{DataType, Quality, Value};
use crate::error::{Error, Result};
use async_trait::async_trait;
use parking_lot::Mutex;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::net::TcpStream;
use tokio::time::{timeout, Duration};

pub struct ModbusTcpDriver {
    host: String,
    port: u16,
    unit_id: u8,
    client: Arc<Mutex<Option<ModbusClient>>>,
    config: ModbusConfig,
}

#[derive(Debug, Clone)]
pub struct ModbusConfig {
    pub host: String,
    pub port: u16,
    pub unit_id: u8,
    #[serde(default = "default_timeout")]
    pub timeout_ms: u32,
    #[serde(default = "default_retry")]
    pub retry_count: u32,
    #[serde(default = "default_retry_delay")]
    pub retry_delay_ms: u32,
}

fn default_timeout() -> u32 {
    5000
}

fn default_retry() -> u32 {
    3
}

fn default_retry_delay() -> u32 {
    1000
}

impl Default for ModbusConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            port: 502,
            unit_id: 1,
            timeout_ms: default_timeout(),
            retry_count: default_retry(),
            retry_delay_ms: default_retry_delay(),
        }
    }
}

struct ModbusClient {
    stream: TcpStream,
}

impl ModbusTcpDriver {
    pub fn new(host: &str, port: u16, unit_id: u8) -> Self {
        Self::with_config(ModbusConfig {
            host: host.to_string(),
            port,
            unit_id,
            ..Default::default()
        })
    }

    pub fn with_config(config: ModbusConfig) -> Self {
        Self {
            host: config.host.clone(),
            port: config.port,
            unit_id: config.unit_id,
            client: Arc::new(Mutex::new(None)),
            config,
        }
    }

    async fn with_retry<F, T>(&self, operation: F) -> Result<T>
    where
        F: Fn() -> Result<T>,
    {
        let mut last_error = Error::Communication("Unknown error".to_string());

        for attempt in 0..self.config.retry_count {
            match operation() {
                Ok(result) => return Ok(result),
                Err(e) => {
                    last_error = e;
                    if attempt < self.config.retry_count - 1 {
                        tokio::time::sleep(Duration::from_millis(
                            self.config.retry_delay_ms as u64,
                        ))
                        .await;
                    }
                }
            }
        }

        Err(last_error)
    }

    fn parse_address(address: &str) -> Result<(u16, u16)> {
        let parts: Vec<&str> = address.split('.').collect();
        if parts.len() != 2 {
            return Err(Error::Configuration(format!(
                "Invalid address format: {}. Expected: 'type.offset' (e.g., 'holding.0')",
                address
            )));
        }

        let (coil_type, offset) = match parts[0].to_lowercase().as_str() {
            "coil" | "coils" | "0x" => (0, parts[1].parse::<u16>().map_err(|_| {
                Error::Configuration(format!("Invalid offset: {}", parts[1]))
            })?),
            "discrete" | "discretes" | "input" | "1x" => (1, parts[1].parse::<u16>().map_err(|_| {
                Error::Configuration(format!("Invalid offset: {}", parts[1]))
            })?),
            "holding" | "holdings" | "3x" => (3, parts[1].parse::<u16>().map_err(|_| {
                Error::Configuration(format!("Invalid offset: {}", parts[1]))
            })?),
            "input" | "inputs" | "4x" => (4, parts[1].parse::<u16>().map_err(|_| {
                Error::Configuration(format!("Invalid offset: {}", parts[1]))
            })?),
            _ => {
                return Err(Error::Configuration(format!(
                    "Unknown address type: {}. Valid types: coil, discrete, holding, input",
                    parts[0]
                )))
            }
        };

        Ok((coil_type, offset))
    }
}

#[async_trait]
impl crate::communication::CommunicationDriver for ModbusTcpDriver {
    fn name(&self) -> &str {
        &self.host
    }

    fn is_connected(&self) -> bool {
        self.client.lock().is_some()
    }

    async fn connect(&self) -> Result<()> {
        let address = format!("{}:{}", self.host, self.port);
        
        let connect_future = TcpStream::connect(&address);
        let stream = timeout(
            Duration::from_millis(self.config.timeout_ms as u64),
            connect_future,
        )
        .await
        .map_err(|_| Error::Communication("Connection timeout".to_string()))?
        .map_err(|e| Error::Communication(format!("Failed to connect: {}", e)))?;

        self.client.lock().replace(ModbusClient { stream });

        tracing::info!("Connected to Modbus TCP device at {}", address);
        Ok(())
    }

    async fn disconnect(&self) -> Result<()> {
        self.client.lock().take();
        tracing::info!("Disconnected from Modbus TCP device");
        Ok(())
    }

    async fn read(&self, address: &str, data_type: DataType) -> Result<Value> {
        let (coil_type, offset) = Self::parse_address(address)?;

        let result = self
            .with_retry(|| {
                let client = self.client.lock();
                let client = client.as_ref().ok_or_else(|| {
                    Error::Communication("Not connected".to_string())
                })?;

                let value = match (coil_type, &data_type) {
                    (3 | 4, DataType::Bool) => {
                        let value = self.read_holding_bits(client, offset, 1)?[0];
                        Value::Bool(value)
                    }
                    (3 | 4, DataType::Int | DataType::DInt | DataType::Real) => {
                        let values = self.read_holdingRegisters(client, offset, 2)?;
                        let combined = ((values[0] as u32) << 16) | (values[1] as u32);
                        
                        match data_type {
                            DataType::Int => Value::Int(combined as i32),
                            _ => Value::Real(bytemuck::cast::<u32, f32>(combined) as f64),
                        }
                    }
                    _ => {
                        return Err(Error::Configuration(format!(
                            "Unsupported read operation: type={:?}, address={}",
                            data_type, address
                        )));
                    }
                };

                Ok(value)
            })
            .await;

        result
    }

    async fn write(&self, address: &str, value: &Value) -> Result<()> {
        let (coil_type, offset) = Self::parse_address(address)?;

        if coil_type != 3 {
            return Err(Error::Configuration(
                "Write only supported for holding registers".to_string(),
            ));
        }

        let _ = self
            .with_retry(|| {
                let client = self.client.lock();
                let client = client.as_ref().ok_or_else(|| {
                    Error::Communication("Not connected".to_string())
                })?;

                match value {
                    Value::Bool(b) => {
                        self.write_single_coil(client, offset, *b)?;
                    }
                    Value::Int(i) => {
                        let words = [
                            ((*i as u32) >> 16) as u16,
                            (*i as u32) as u16,
                        ];
                        self.write_holding_registers(client, offset, &words)?;
                    }
                    Value::Real(r) as f => {
                        let bits = bytemuck::cast::<f32, u32>(*r as f32);
                        let words = [(bits >> 16) as u16, bits as u16];
                        self.write_holding_registers(client, offset, &words)?;
                    }
                    Value::String(s) => {
                        return Err(Error::Configuration(
                            "String write not yet implemented".to_string(),
                        ));
                    }
                }

                Ok(())
            })
            .await;

        Ok(())
    }
}

impl ModbusTcpDriver {
    fn read_holding_bits(&self, client: &ModbusClient, address: u16, count: u16) -> Result<Vec<bool>> {
        let request = ModbusRequest::read_coils(address, count);
        let response = self.send_request(client, request)?;
        
        let bytes = &response.data[1..];
        let mut values = Vec::with_capacity(count as usize);
        for i in 0..count {
            let byte_idx = (i / 8) as usize;
            let bit_idx = (i % 8) as usize;
            if byte_idx < bytes.len() {
                values.push((bytes[byte_idx] & (1 << bit_idx)) != 0);
            }
        }
        
        Ok(values)
    }

    fn read_holdingRegisters(&self, client: &ModbusClient, address: u16, count: u16) -> Result<Vec<u16>> {
        let request = ModbusRequest::read_holding(address, count);
        let response = self.send_request(client, request)?;
        
        let mut values = Vec::with_capacity((count * 2) as usize);
        for chunk in response.data.chunks(2) {
            if chunk.len() == 2 {
                values.push(((chunk[0] as u16) << 8) | (chunk[1] as u16));
            }
        }
        
        Ok(values)
    }

    fn write_single_coil(&self, client: &ModbusClient, address: u16, value: bool) -> Result<()> {
        let request = ModbusRequest::write_single_coil(address, value);
        let _ = self.send_request(client, request)?;
        Ok(())
    }

    fn write_holding_registers(&self, client: &ModbusClient, address: u16, values: &[u16]) -> Result<()> {
        let request = ModbusRequest::write_multiple(address, values);
        let _ = self.send_request(client, request)?;
        Ok(())
    }

    fn send_request(&self, client: &ModbusClient, request: ModbusRequest) -> Result<ModbusResponse> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        
        let mut stream = client.stream.try_clone().map_err(|e| {
            Error::Communication(format!("Failed to clone stream: {}", e))
        })?;

        let timeout_duration = Duration::from_millis(self.config.timeout_ms as u64);

        let runtime = tokio::runtime::Handle::current();
        runtime.block_on(async {
            let _ = stream.set_read_timeout(Some(timeout_duration));
            let _ = stream.set_write_timeout(Some(timeout_duration));
            
            stream.write_all(&request.to_bytes()).await.map_err(|e| {
                Error::Communication(format!("Write failed: {}", e))
            })?;

            let mut response = vec![0u8; 260];
            let n = stream.read(&mut response).await.map_err(|e| {
                Error::Communication(format!("Read failed: {}", e))
            })?;

            response.truncate(n);
            ModbusResponse::parse(&response)
        })
    }
}

struct ModbusRequest {
    transaction_id: u16,
    protocol_id: u16,
    unit_id: u8,
    function_code: u8,
    data: Vec<u8>,
}

impl ModbusRequest {
    fn read_coils(address: u16, count: u16) -> Self {
        Self {
            transaction_id: rand::random(),
            protocol_id: 0,
            unit_id: 1,
            function_code: 0x01,
            data: vec![
                (address >> 8) as u8,
                address as u8,
                (count >> 8) as u8,
                count as u8,
            ],
        }
    }

    fn read_holding(address: u16, count: u16) -> Self {
        Self {
            transaction_id: rand::random(),
            protocol_id: 0,
            unit_id: 1,
            function_code: 0x03,
            data: vec![
                (address >> 8) as u8,
                address as u8,
                (count >> 8) as u8,
                count as u8,
            ],
        }
    }

    fn write_single_coil(address: u16, value: bool) -> Self {
        let value = if value { 0xFF00 } else { 0x0000 };
        Self {
            transaction_id: rand::random(),
            protocol_id: 0,
            unit_id: 1,
            function_code: 0x05,
            data: vec![
                (address >> 8) as u8,
                address as u8,
                (value >> 8) as u8,
                value as u8,
            ],
        }
    }

    fn write_multiple(address: u16, values: &[u16]) -> Self {
        let count = values.len() as u16;
        let mut data = vec![
            (address >> 8) as u8,
            address as u8,
            (count >> 8) as u8,
            count as u8,
            (count * 2) as u8,
        ];
        
        for &val in values {
            data.push((val >> 8) as u8);
            data.push(val as u8);
        }

        Self {
            transaction_id: rand::random(),
            protocol_id: 0,
            unit_id: 1,
            function_code: 0x10,
            data,
        }
    }

    fn to_bytes(&self) -> Vec<u8> {
        let length = self.data.len() + 2;
        let mut bytes = Vec::with_capacity(7 + self.data.len());
        
        bytes.extend_from_slice(&self.transaction_id.to_be_bytes());
        bytes.extend_from_slice(&self.protocol_id.to_be_bytes());
        bytes.extend_from_slice(&(length as u16).to_be_bytes());
        bytes.push(self.unit_id);
        bytes.push(self.function_code);
        bytes.extend_from_slice(&self.data);

        bytes
    }
}

struct ModbusResponse {
    function_code: u8,
    data: Vec<u8>,
    exception_code: Option<u8>,
}

impl ModbusResponse {
    fn parse(bytes: &[u8]) -> Result<Self> {
        if bytes.len() < 5 {
            return Err(Error::Communication("Response too short".to_string()));
        }

        let function_code = bytes[1];
        let exception_code = if function_code & 0x80 != 0 {
            Some(bytes[2])
        } else {
            None
        };

        let data = bytes[3..].to_vec();

        if let Some(code) = exception_code {
            return Err(Error::Communication(format!(
                "Modbus exception: {}",
                code
            )));
        }

        Ok(Self {
            function_code,
            data,
            exception_code,
        })
    }
}
