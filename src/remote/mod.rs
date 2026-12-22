use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteAccessConfig {
    pub enabled: bool,
    pub port: u16,
    pub bind_address: String,
    pub require_auth: bool,
    pub allowed_origins: Vec<String>,
    pub max_connections: usize,
    pub enable_websocket: bool,
    pub enable_sse: bool,
    pub enable_rest: bool,
    pub tls_enabled: bool,
    pub tls_cert_path: Option<String>,
    pub tls_key_path: Option<String>,
}

impl Default for RemoteAccessConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            port: 8080,
            bind_address: "0.0.0.0".to_string(),
            require_auth: true,
            allowed_origins: vec!["*".to_string()],
            max_connections: 100,
            enable_websocket: true,
            enable_sse: true,
            enable_rest: true,
            tls_enabled: false,
            tls_cert_path: None,
            tls_key_path: None,
        }
    }
}
