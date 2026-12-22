use crate::data::variable::{DataType, Quality, Value};
use crate::error::Result;
use async_trait::async_trait;
use chrono::Utc;
use parking_lot::RwLock;
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulatorConfig {
    pub variables: Vec<SimulatedVariableConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulatedVariableConfig {
    pub address: String,
    pub initial_value: f64,
    pub behavior: SimulationBehavior,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum SimulationBehavior {
    Constant,
    RandomWalk {
        min: f64,
        max: f64,
        step: f64,
    },
    Sine {
        amplitude: f64,
        frequency: f64,
        phase: f64,
        offset: f64,
    },
    Square {
        amplitude: f64,
        frequency: f64,
        offset: f64,
    },
    Triangle {
        amplitude: f64,
        frequency: f64,
        offset: f64,
    },
}

impl Default for SimulationBehavior {
    fn default() -> Self {
        Self::Constant
    }
}

struct SimulatedVariable {
    address: String,
    current_value: f64,
    initial_value: f64,
    behavior: SimulationBehavior,
    last_update: chrono::DateTime<Utc>,
}

impl SimulatedVariable {
    fn update(&mut self) -> f64 {
        let now = Utc::now();
        let elapsed = (now - self.last_update).num_milliseconds() as f64 / 1000.0;
        self.last_update = now;

        let mut rng = rand::thread_rng();

        self.current_value = match &self.behavior {
            SimulationBehavior::Constant => self.initial_value,
            SimulationBehavior::RandomWalk { min, max, step } => {
                let delta = (rng.gen::<f64>() - 0.5) * 2.0 * step;
                (self.current_value + delta).clamp(*min, *max)
            }
            SimulationBehavior::Sine {
                amplitude,
                frequency,
                phase,
                offset,
            } => offset + amplitude * (2.0 * std::f64::consts::PI * frequency * elapsed + phase).sin(),
            SimulationBehavior::Square {
                amplitude,
                frequency,
                offset,
            } => {
                let period = 1.0 / frequency;
                let phase = (elapsed % period) / period;
                if phase < 0.5 {
                    offset + amplitude
                } else {
                    offset - amplitude
                }
            }
            SimulationBehavior::Triangle {
                amplitude,
                frequency,
                offset,
            } => {
                let period = 1.0 / frequency;
                let phase = (elapsed % period) / period;
                if phase < 0.5 {
                    offset + amplitude * (4.0 * phase - 1.0)
                } else {
                    offset + amplitude * (3.0 - 4.0 * phase)
                }
            }
        };

        self.current_value
    }
}

pub struct SimulatorDriver {
    variables: Arc<RwLock<HashMap<String, SimulatedVariable>>>,
    connected: Arc<RwLock<bool>>,
    config: SimulatorConfig,
}

impl Default for SimulatorDriver {
    fn default() -> Self {
        Self::new(SimulatorConfig {
            variables: Vec::new(),
        })
    }
}

impl SimulatorDriver {
    pub fn new(config: SimulatorConfig) -> Self {
        Self {
            variables: Arc::new(RwLock::new(HashMap::new())),
            connected: Arc::new(RwLock::new(false)),
            config,
        }
    }

    pub fn with_variables(variables: Vec<SimulatedVariableConfig>) -> Self {
        let config = SimulatorConfig { variables };
        Self::new(config)
    }
}

impl SimulatorDriver {
    pub fn add_variable(&self, config: SimulatedVariableConfig) {
        let mut vars = self.variables.write();
        vars.insert(
            config.address.clone(),
            SimulatedVariable {
                address: config.address.clone(),
                current_value: config.initial_value,
                initial_value: config.initial_value,
                behavior: config.behavior,
                last_update: Utc::now(),
            },
        );
    }

    pub fn set_value(&self, address: &str, value: f64) -> Option<f64> {
        let mut vars = self.variables.write();
        if let Some(var) = vars.get_mut(address) {
            var.current_value = value;
            Some(value)
        } else {
            None
        }
    }

    pub fn get_value(&self, address: &str) -> Option<f64> {
        let vars = self.variables.read();
        vars.get(address).map(|v| v.current_value)
    }

    fn update_and_get(&self, address: &str) -> Option<f64> {
        let mut vars = self.variables.write();
        if let Some(var) = vars.get_mut(address) {
            Some(var.update())
        } else {
            None
        }
    }
}

#[async_trait]
impl crate::communication::CommunicationDriver for SimulatorDriver {
    fn name(&self) -> &str {
        "Simulator"
    }

    fn is_connected(&self) -> bool {
        *self.connected.read()
    }

    async fn connect(&self) -> Result<()> {
        for config in &self.config.variables {
            self.add_variable(config.clone());
        }

        *self.connected.write() = true;
        tracing::info!("Simulator driver connected");
        Ok(())
    }

    async fn disconnect(&self) -> Result<()> {
        *self.connected.write() = false;
        tracing::info!("Simulator driver disconnected");
        Ok(())
    }

    async fn read(&self, address: &str, data_type: DataType) -> Result<Value> {
        if !self.is_connected() {
            return Err(crate::error::Error::Communication(
                "Simulator not connected".to_string(),
            ));
        }

        let value = match data_type {
            DataType::Bool => {
                self.update_and_get(address)
                    .map(|v| Value::Bool(v.abs() > 0.5))
                    .unwrap_or(Value::Bool(false))
            }
            DataType::Int | DataType::DInt => {
                self.update_and_get(address)
                    .map(|v| Value::Int(v as i32))
                    .unwrap_or(Value::Int(0))
            }
            DataType::Real => {
                self.update_and_get(address)
                    .map(Value::Real)
                    .unwrap_or(Value::Real(0.0))
            }
            DataType::String => {
                let v = self.update_and_get(address).unwrap_or(0.0);
                Value::String(format!("{:.2}", v))
            }
        };

        Ok(value)
    }

    async fn write(&self, address: &str, value: &Value) -> Result<()> {
        if !self.is_connected() {
            return Err(crate::error::Error::Communication(
                "Simulator not connected".to_string(),
            ));
        }

        let f64_value = match value {
            Value::Bool(b) => if *b { 1.0 } else { 0.0 },
            Value::Int(i) => *i as f64,
            Value::Real(r) => *r,
            Value::String(s) => s.parse().unwrap_or(0.0),
        };

        self.set_value(address, f64_value);
        Ok(())
    }
}

pub fn create_default_simulator() -> SimulatorDriver {
    let variables = vec![
        SimulatedVariableConfig {
            address: "temp_tank_1".to_string(),
            initial_value: 50.0,
            behavior: SimulationBehavior::Sine {
                amplitude: 15.0,
                frequency: 0.05,
                phase: 0.0,
                offset: 50.0,
            },
        },
        SimulatedVariableConfig {
            address: "temp_tank_2".to_string(),
            initial_value: 60.0,
            behavior: SimulationBehavior::Sine {
                amplitude: 10.0,
                frequency: 0.03,
                phase: std::f64::consts::PI / 4.0,
                offset: 60.0,
            },
        },
        SimulatedVariableConfig {
            address: "flow_rate".to_string(),
            initial_value: 100.0,
            behavior: SimulationBehavior::RandomWalk {
                min: 50.0,
                max: 150.0,
                step: 2.0,
            },
        },
        SimulatedVariableConfig {
            address: "pressure".to_string(),
            initial_value: 3.0,
            behavior: SimulationBehavior::Sine {
                amplitude: 0.5,
                frequency: 0.1,
                phase: 0.0,
                offset: 3.0,
            },
        },
        SimulatedVariableConfig {
            address: "level_tank_1".to_string(),
            initial_value: 50.0,
            behavior: SimulationBehavior::Triangle {
                amplitude: 30.0,
                frequency: 0.02,
                offset: 50.0,
            },
        },
        SimulatedVariableConfig {
            address: "level_tank_2".to_string(),
            initial_value: 40.0,
            behavior: SimulationBehavior::RandomWalk {
                min: 20.0,
                max: 80.0,
                step: 1.0,
            },
        },
        SimulatedVariableConfig {
            address: "pump_running".to_string(),
            initial_value: 1.0,
            behavior: SimulationBehavior::Square {
                amplitude: 0.5,
                frequency: 0.01,
                offset: 0.5,
            },
        },
        SimulatedVariableConfig {
            address: "valve_open".to_string(),
            initial_value: 75.0,
            behavior: SimulationBehavior::Sine {
                amplitude: 20.0,
                frequency: 0.025,
                phase: std::f64::consts::PI / 3.0,
                offset: 50.0,
            },
        },
    ];

    SimulatorDriver::with_variables(variables)
}
