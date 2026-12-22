use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScriptEngine {
    pub enabled: bool,
    pub max_execution_time_ms: u32,
    pub max_memory_mb: u32,
}

impl Default for ScriptEngine {
    fn default() -> Self {
        Self {
            enabled: true,
            max_execution_time_ms: 5000,
            max_memory_mb: 64,
        }
    }
}
