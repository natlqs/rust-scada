# RustSCADA - Technical Architecture Document

## 1. System Architecture

### 1.1 High-Level Architecture

RustSCADA follows a modern layered architecture with clear separation of concerns:

```
┌────────────────────────────────────────────────────────────────┐
│                      Presentation Layer                         │
│  ┌──────────────────────────────────────────────────────────┐ │
│  │                    React Web UI                           │ │
│  │  Process Displays │ Alarms │ Trends │ Navigation         │ │
│  └──────────────────────────────────────────────────────────┘ │
│                              │                                  │
│                    WebSocket / HTTP                           │
│                              │                                  │
├──────────────────────────────┼──────────────────────────────────┤
│                     Application Layer                          │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐    │
│  │ Alarm Eng. │  │ Trend Eng.  │  │  HMI Renderer       │    │
│  └─────────────┘  └─────────────┘  └─────────────────────┘    │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐    │
│  │ User Mgmt   │  │ Config Mgr  │  │  Pub/Sub Engine     │    │
│  └─────────────┘  └─────────────┘  └─────────────────────┘    │
│                              │                                  │
├──────────────────────────────┼──────────────────────────────────┤
│                       Domain Layer                             │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐    │
│  │ Variables  │  │ Alarms      │  │  Archives            │    │
│  │  Store     │  │  State      │  │   Manager           │    │
│  └─────────────┘  └─────────────┘  └─────────────────────┘    │
│                              │                                  │
├──────────────────────────────┼──────────────────────────────────┤
│                  Infrastructure Layer                           │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐    │
│  │  Modbus     │  │  OPC UA     │  │  Simulator          │    │
│  │  Driver    │  │  Client     │  │  Driver             │    │
│  └─────────────┘  └─────────────┘  └─────────────────────┘    │
│  ┌─────────────┐  ┌─────────────┐                              │
│  │  SQLite    │  │  Config     │                              │
│  │  Database  │  │  Loader     │                              │
│  └─────────────┘  └─────────────┘                              │
└────────────────────────────────────────────────────────────────┘
```

### 1.2 Component Interaction Diagram

```mermaid
sequenceDiagram
    participant UI as Web UI
    participant WS as WebSocket Server
    participant Sub as Pub/Sub Engine
    participant Var as Variable Store
    participant Drv as Communication Driver
    participant PLC as PLC Device
    participant Alm as Alarm Engine
    participant Tnd as Trend Logger
    participant DB as SQLite Database

    Note over PLC,DB: Startup Phase
    Drv->>DB: Load device configuration
    Var->>DB: Load variable definitions
    Alm->>DB: Load alarm definitions
    
    Note over PLC,UI: Runtime Phase
    PLC->>Drv: Poll data
    Drv->>Var: Update variable value
    Var->>Sub: Notify subscribers
    Sub->>WS: Broadcast update
    WS->>UI: WebSocket message
    
    Var->>Alm: Check alarm conditions
    Alm->>DB: Log alarm events
    Alm->>Sub: Publish alarm updates
    Sub->>WS: Broadcast alarm
    WS->>UI: Alarm notification
    
    Var->>Tnd: Sample data
    Tnd->>DB: Archive samples
```

## 2. Core Data Structures

### 2.1 Process Variable

```rust
// Domain: data/variable.rs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessVariable {
    pub id: String,
    pub name: String,
    pub device_id: String,
    pub address: String,
    pub data_type: DataType,
    pub value: Value,
    pub quality: Quality,
    pub timestamp: DateTime<Utc>,
    pub scan_rate_ms: u32,
    pub enabled: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum DataType {
    Bool,
    Int,
    DInt,
    Real,
    String,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Quality {
    Good,
    Bad,
    Uncertain,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    Bool(bool),
    Int(i32),
    Real(f64),
    String(String),
}
```

### 2.2 Alarm

```rust
// Domain: alarms/alarm.rs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlarmDefinition {
    pub id: String,
    pub name: String,
    pub variable_id: String,
    pub alarm_type: AlarmType,
    pub priority: u8,
    pub message: String,
    pub limits: Option<AlarmLimits>,
    pub enabled: bool,
    pub actions: Vec<AlarmAction>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum AlarmType {
    Digital,      // On/Off state
    HighHigh,     // HH limit
    High,         // H limit
    Low,          // L limit
    LowLow,       // LL limit
    Deviation,    // Deviation from setpoint
    RateOfChange, // Rapid changes
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum AlarmState {
    Inactive,
    ActiveUnack,
    ActiveAck,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlarmLimits {
    pub hh: Option<f64>,  // High-High limit
    pub h: Option<f64>,    // High limit
    pub l: Option<f64>,   // Low limit
    pub ll: Option<f64>,  // Low-Low limit
    pub deadband: f64,    // Alarm deadband
}
```

### 2.3 Trend Archive

```rust
// Domain: trends/archive.rs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendArchive {
    pub id: String,
    pub name: String,
    pub variable_ids: Vec<String>,
    pub sample_interval_ms: u32,
    pub retention_days: u32,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendSample {
    pub timestamp: DateTime<Utc>,
    pub values: Vec<SampleValue>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SampleValue {
    pub variable_id: String,
    pub value: Value,
    pub quality: Quality,
}
```

## 3. Communication Layer

### 3.1 Driver Architecture

```rust
// Communication: driver.rs
pub trait CommunicationDriver: Send + Sync {
    fn connect(&self) -> Pin<Box<dyn Future<Output = Result<(), Error>> + Send + '_>>;
    fn disconnect(&self) -> Pin<Box<dyn Future<Output = Result<(), Error>> + Send + '_>>;
    fn is_connected(&self) -> bool;
    fn read(&self, address: &str, data_type: DataType) -> Pin<Box<dyn Future<Output = Result<Value, Error>> + Send + '_>>;
    fn write(&self, address: &str, value: &Value) -> Pin<Box<dyn Future<Output = Result<(), Error>> + Send + '_>>;
    fn read_multiple(&self, addresses: &[(&str, DataType)]) -> Pin<Box<dyn Future<Output = Result<Vec<Value>, Error>> + Send + '_>>;
}

pub struct DriverManager {
    drivers: HashMap<String, Arc<dyn CommunicationDriver>>,
    devices: HashMap<String, DeviceConfig>,
}

impl DriverManager {
    pub fn get_driver(&self, protocol: &str) -> Option<Arc<dyn CommunicationDriver>>;
    pub fn register_driver(&mut self, protocol: String, driver: Arc<dyn CommunicationDriver>);
}
```

### 3.2 Modbus TCP Driver

```rust
// Communication: modbus_tcp.rs
pub struct ModbusTcpDriver {
    host: String,
    port: u16,
    unit_id: u8,
    client: Arc<tokio::sync::Mutex<Option<modbus::Client>>>,
    config: ModbusConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ModbusConfig {
    pub host: String,
    pub port: u16,
    pub unit_id: u8,
    pub timeout_ms: u32,
    pub retry_count: u32,
    pub retry_delay_ms: u32,
}

impl CommunicationDriver for ModbusTcpDriver {
    async fn connect(&self) -> Result<(), Error> { ... }
    async fn disconnect(&self) -> Result<(), Error> { ... }
    async fn read(&self, address: &str, data_type: DataType) -> Result<Value, Error> { ... }
    async fn write(&self, address: &str, value: &Value) -> Result<(), Error> { ... }
}
```

### 3.3 Simulator Driver

```rust
// Communication: simulator.rs
pub struct SimulatorDriver {
    variables: Arc<RwLock<HashMap<String, SimulatedVariable>>>,
    config: SimulatorConfig,
}

struct SimulatedVariable {
    initial_value: Value,
    current_value: Value,
    behavior: SimulationBehavior,
    noise_range: Option<(f64, f64)>,
    sine_config: Option<SineConfig>,
}

#[derive(Debug, Clone)]
pub enum SimulationBehavior {
    Constant,
    RandomWalk { min: f64, max: f64, step: f64 },
    Sine { amplitude: f64, frequency: f64, phase: f64 },
    Square { amplitude: f64, frequency: f64 },
    Ramp { start: f64, end: f64, duration_ms: u64 },
}

impl CommunicationDriver for SimulatorDriver {
    async fn connect(&self) -> Result<(), Error> { 
        self.variables.write().await.insert("connected".into(), SimulatedVariable { ... });
        Ok(())
    }
    async fn read(&self, address: &str, data_type: DataType) -> Result<Value, Error> { ... }
}
```

## 4. Application Services

### 4.1 Variable Store

```rust
// Data: store.rs
pub struct VariableStore {
    variables: Arc<RwLock<HashMap<String, ProcessVariable>>>,
    subscribers: Arc<RwLock<HashMap<String, Vec<Uuid>>>>,
    notifier: broadcast::Sender<VariableUpdate>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VariableUpdate {
    pub variable_id: String,
    pub value: Value,
    pub quality: Quality,
    pub timestamp: DateTime<Utc>,
}

impl VariableStore {
    pub async fn get(&self, id: &str) -> Option<ProcessVariable>;
    pub async fn set_value(&self, id: &str, value: Value, quality: Quality) -> Result<(), Error>;
    pub async fn subscribe(&self, variable_ids: Vec<String>) -> broadcast::Receiver<VariableUpdate>;
    pub async fn get_all(&self) -> Vec<ProcessVariable>;
}
```

### 4.2 Pub/Sub Engine

```rust
// Data: subscription.rs
pub struct SubscriptionManager {
    sessions: Arc<RwLock<HashMap<Uuid, SubscriptionSession>>>,
    broadcast_tx: Arc<broadcast::Sender<SubscriptionMessage>>,
}

pub struct SubscriptionSession {
    pub id: Uuid,
    pub user_id: Option<String>,
    pub subscribed_variables: HashSet<String>,
    pub tx: mpsc::Sender<SubscriptionMessage>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum SubscriptionMessage {
    VariableUpdate { variable_id: String, value: Value, quality: Quality, timestamp: DateTime<Utc> },
    AlarmUpdate { alarm_id: String, state: AlarmState, event: AlarmEvent },
    SystemStatus { connected_devices: u32, total_variables: u32 },
}

impl SubscriptionManager {
    pub async fn create_session(&self, user_id: Option<String>) -> Uuid;
    pub async fn subscribe(&self, session_id: Uuid, variable_ids: Vec<String>) -> Result<(), Error>;
    pub async fn unsubscribe(&self, session_id: Uuid, variable_ids: Vec<String>);
    pub async fn remove_session(&self, session_id: Uuid);
}
```

### 4.3 Alarm Engine

```rust
// Alarms: engine.rs
pub struct AlarmEngine {
    definitions: Arc<RwLock<HashMap<String, AlarmDefinition>>>,
    active_alarms: Arc<RwLock<HashMap<String, AlarmState>>>,
    notifier: Arc<AlarmNotifier>,
    store: Arc<VariableStore>,
    db: Arc<Database>,
}

impl AlarmEngine {
    pub async fn initialize(&self, config: &[AlarmDefinition]) -> Result<(), Error>;
    pub async fn check_variable(&self, variable_id: &str, value: &Value) -> Vec<AlarmEvent>;
    pub async fn acknowledge(&self, alarm_id: &str, user_id: &str) -> Result<(), Error>;
    pub async fn get_active_alarms(&self) -> Vec<(String, AlarmState)>;
    pub async fn get_alarm_history(&self, limit: u32) -> Result<Vec<AlarmEvent>, Error>;
}
```

## 5. Web Layer

### 5.1 HTTP Server

```rust
// Web: server.rs
pub struct WebServer {
    app_config: AppConfig,
    router: Router,
    variable_store: Arc<VariableStore>,
    alarm_engine: Arc<AlarmEngine>,
    trend_engine: Arc<TrendEngine>,
    auth_service: Arc<AuthService>,
}

impl WebServer {
    pub async fn new(config: AppConfig) -> Result<Self, Error>;
    pub async fn start(&self) -> Result<(), Error>;
}

async fn configure_routes(server: &WebServer) -> Router {
    Router::new()
        .route("/api/auth/login", post(login))
        .route("/api/auth/logout", post(logout))
        .route("/api/auth/me", get(get_current_user))
        .route("/api/variables", get(list_variables))
        .route("/api/variables/{id}", get(get_variable))
        .route("/api/variables/{id}/value", put(write_variable))
        .route("/api/alarms", get(list_alarms))
        .route("/api/alarms/active", get(active_alarms))
        .route("/api/alarms/{id}/ack", post(acknowledge_alarm))
        .route("/api/trends", get(list_trends))
        .route("/api/trends/{id}/data", get(trend_data))
        .route("/ws", get(websocket_handler))
        .with_state(server)
}
```

### 5.2 WebSocket Protocol

```rust
// Web: ws_handler.rs
pub struct WebSocketHandler {
    subscription_manager: Arc<SubscriptionManager>,
    variable_store: Arc<VariableStore>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum WsMessage {
    #[serde(rename = "subscribe")]
    Subscribe { variable_ids: Vec<String> },
    #[serde(rename = "unsubscribe")]
    Unsubscribe { variable_ids: Vec<String> },
    #[serde(rename = "write")]
    Write { variable_id: String, value: serde_json::Value },
    #[serde(rename = "ping")]
    Ping,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum WsResponse {
    #[serde(rename = "subscribed")]
    Subscribed { variable_ids: Vec<String> },
    #[serde(rename = "unsubscribed")]
    Unsubscribed { variable_ids: Vec<String> },
    #[serde(rename = "variable_update")]
    VariableUpdate { variable_id: String, value: serde_json::Value, quality: String, timestamp: String },
    #[serde(rename = "alarm_update")]
    AlarmUpdate { alarm_id: String, state: String, value: serde_json::Value, timestamp: String },
    #[serde(rename = "write_result")]
    WriteResult { variable_id: String, success: bool, error: Option<String> },
    #[serde(rename = "pong")]
    Pong,
}
```

## 6. Database Schema

### 6.1 Entity-Relationship Diagram

```mermaid
erDiagram
    VARIABLE ||--o{ ALARM : triggers
    VARIABLE ||--o{ TREND_ARCHIVE : logged_in
    ALARM ||--o{ ALARM_EVENT : generates
    ALARM_EVENT ||--o| USER : acknowledged_by
    USER ||--o{ AUDIT_LOG : creates
```

### 6.2 Schema Definition

```sql
-- Core tables
CREATE TABLE variables (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    device_id TEXT NOT NULL,
    address TEXT NOT NULL,
    data_type TEXT NOT NULL CHECK (data_type IN ('BOOL', 'INT', 'DINT', 'REAL', 'STRING')),
    scan_rate_ms INTEGER DEFAULT 1000,
    enabled INTEGER DEFAULT 1,
    created_at TEXT DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (device_id) REFERENCES devices(id)
);

CREATE TABLE devices (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    protocol TEXT NOT NULL,
    address TEXT,
    enabled INTEGER DEFAULT 1,
    config TEXT,
    created_at TEXT DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE alarm_definitions (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    variable_id TEXT NOT NULL,
    alarm_type TEXT NOT NULL,
    priority INTEGER DEFAULT 8 CHECK (priority BETWEEN 1 AND 16),
    message TEXT,
    limits TEXT,
    enabled INTEGER DEFAULT 1,
    created_at TEXT DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (variable_id) REFERENCES variables(id)
);

CREATE TABLE alarm_events (
    id TEXT PRIMARY KEY,
    alarm_id TEXT NOT NULL,
    state TEXT NOT NULL CHECK (state IN ('INACTIVE', 'ACTIVE_UNACK', 'ACTIVE_ACK')),
    value TEXT,
    timestamp TEXT NOT NULL,
    acknowledged_by TEXT,
    acknowledged_at TEXT,
    FOREIGN KEY (alarm_id) REFERENCES alarm_definitions(id),
    FOREIGN KEY (acknowledged_by) REFERENCES users(id)
);

CREATE TABLE trend_archives (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    sample_interval_ms INTEGER NOT NULL,
    retention_days INTEGER DEFAULT 30,
    enabled INTEGER DEFAULT 1,
    created_at TEXT DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE trend_archive_variables (
    archive_id TEXT NOT NULL,
    variable_id TEXT NOT NULL,
    PRIMARY KEY (archive_id, variable_id),
    FOREIGN KEY (archive_id) REFERENCES trend_archives(id),
    FOREIGN KEY (variable_id) REFERENCES variables(id)
);

CREATE TABLE users (
    id TEXT PRIMARY KEY,
    username TEXT UNIQUE NOT NULL,
    password_hash TEXT NOT NULL,
    role TEXT NOT NULL CHECK (role IN ('OPERATOR', 'ENGINEER', 'ADMIN')),
    enabled INTEGER DEFAULT 1,
    created_at TEXT DEFAULT CURRENT_TIMESTAMP,
    last_login TEXT
);

CREATE TABLE audit_log (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id TEXT,
    action TEXT NOT NULL,
    resource_type TEXT,
    resource_id TEXT,
    details TEXT,
    ip_address TEXT,
    timestamp TEXT DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (user_id) REFERENCES users(id)
);

CREATE TABLE system_config (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at TEXT DEFAULT CURRENT_TIMESTAMP
);

-- Indexes for performance
CREATE INDEX idx_variables_device ON variables(device_id);
CREATE INDEX idx_alarm_events_alarm ON alarm_events(alarm_id);
CREATE INDEX idx_alarm_events_timestamp ON alarm_events(timestamp);
CREATE INDEX idx_audit_log_user ON audit_log(user_id);
CREATE INDEX idx_audit_log_timestamp ON audit_log(timestamp);
```

## 7. Configuration Management

### 7.1 Configuration Hierarchy

```rust
// Config: app_config.rs
#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub logging: LoggingConfig,
    pub devices: Vec<DeviceConfig>,
    pub variables: Vec<VariableConfig>,
    pub alarms: Vec<AlarmConfig>,
    pub trends: Vec<TrendConfig>,
    pub users: Vec<UserConfig>,
}

impl AppConfig {
    pub fn load_from_file(path: &Path) -> Result<Self, Error>;
    pub fn load_from_env(prefix: &str) -> Result<Self, Error>;
    pub fn merge(&mut self, other: AppConfig);
}
```

### 7.2 Configuration Files

**config.json** (Main configuration):
```json
{
  "server": {
    "host": "0.0.0.0",
    "port": 8080,
    "static_files": "./frontend/dist"
  },
  "database": {
    "path": "./data/scada.db",
    "max_connections": 10
  },
  "logging": {
    "level": "info",
    "file": "./logs/scada.log"
  }
}
```

**devices.json** (Device configurations):
```json
[
  {
    "id": "sim1",
    "name": "Simulator",
    "protocol": "simulator",
    "enabled": true,
    "config": {
      "variables": [
        { "address": "temp_01", "type": "sine", "min": 0, "max": 100 },
        { "address": "flow_01", "type": "random_walk", "min": 0, "max": 200 }
      ]
    }
  }
]
```

## 8. Error Handling

### 8.1 Error Types

```rust
// Error handling
#[derive(Debug, thiserror::Error)]
pub enum ScadaError {
    #[error("Communication error: {0}")]
    Communication(String),
    
    #[error("Variable not found: {0}")]
    VariableNotFound(String),
    
    #[error("Alarm not found: {0}")]
    AlarmNotFound(String),
    
    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),
    
    #[error("Configuration error: {0}")]
    Configuration(String),
    
    #[error("Authentication error: {0}")]
    Authentication(String),
    
    #[error("Authorization error: {0}")]
    Authorization(String),
    
    #[error("Validation error: {0}")]
    Validation(String),
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, ScadaError>;
```

### 8.2 Error Recovery

- **Communication Failures**: Automatic reconnection with exponential backoff (1s, 2s, 4s, 8s, max 60s)
- **Database Failures**: Connection pooling with retry logic
- **WebSocket Disconnections**: Client-side reconnection with session state recovery
- **Validation Errors**: Detailed error messages with field-level details

## 9. Security

### 9.1 Authentication

```rust
// Users: auth.rs
pub struct AuthService {
    db: Arc<Database>,
    jwt_secret: String,
    token_expiry_hours: u64,
}

impl AuthService {
    pub async fn login(&self, username: &str, password: &str) -> Result<AuthToken, ScadaError>;
    pub async fn logout(&self, token: &str) -> Result<(), ScadaError>;
    pub async fn validate_token(&self, token: &str) -> Result<User, ScadaError>;
    pub async fn hash_password(&self, password: &str) -> Result<String, ScadaError>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthToken {
    pub token: String,
    pub user_id: String,
    pub username: String,
    pub role: Role,
    pub expires_at: DateTime<Utc>,
}
```

### 9.2 Role-Based Access Control

```rust
// Users: rbac.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    Operator,
    Engineer,
    Admin,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Permission {
    pub resource: Resource,
    pub actions: Vec<Action>,
}

pub enum Resource {
    Variables,
    Alarms,
    Trends,
    Displays,
    Users,
    System,
}

pub enum Action {
    Read,
    Write,
    Configure,
    Delete,
    Admin,
}

impl Role {
    pub fn permissions(&self) -> Vec<Permission> {
        match self {
            Role::Operator => vec![
                Permission { resource: Resource::Variables, actions: vec![Action::Read, Action::Write] },
                Permission { resource: Resource::Alarms, actions: vec![Action::Read] },
                Permission { resource: Resource::Trends, actions: vec![Action::Read] },
            ],
            Role::Engineer => vec![
                Permission { resource: Resource::Variables, actions: vec![Action::Read, Action::Write, Action::Configure] },
                Permission { resource: Resource::Alarms, actions: vec![Action::Read, Action::Write, Action::Configure] },
                Permission { resource: Resource::Trends, actions: vec![Action::Read, Action::Write, Action::Configure] },
                Permission { resource: Resource::Displays, actions: vec![Action::Read, Action::Write, Action::Configure] },
            ],
            Role::Admin => vec![
                Permission { resource: Resource::Variables, actions: vec![Action::Admin] },
                Permission { resource: Resource::Alarms, actions: vec![Action::Admin] },
                Permission { resource: Resource::Trends, actions: vec![Action::Admin] },
                Permission { resource: Resource::Displays, actions: vec![Action::Admin] },
                Permission { resource: Resource::Users, actions: vec![Action::Admin] },
                Permission { resource: Resource::System, actions: vec![Action::Admin] },
            ],
        }
    }
}
```

## 10. Testing Strategy

### 10.1 Unit Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_variable_store_set_get() {
        let store = VariableStore::new();
        let var = ProcessVariable {
            id: "test_1".into(),
            name: "Test Variable".into(),
            // ... other fields
            value: Value::Int(42),
            // ...
        };
        
        store.set("test_1", var.clone()).await;
        let retrieved = store.get("test_1").await;
        
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().value, Value::Int(42));
    }

    #[tokio::test]
    async fn test_alarm_high_limit() {
        let alarm = AlarmDefinition {
            id: "high_temp".into(),
            alarm_type: AlarmType::High,
            limits: Some(AlarmLimits { h: Some(80.0), .. }),
            // ...
        };
        
        let event = alarm.check(Value::Real(85.0));
        assert!(event.is_some());
        assert_eq!(event.unwrap().state, AlarmState::ActiveUnack);
    }
}
```

### 10.2 Integration Tests

```rust
#[tokio::test]
async fn test_modbus_read_write() {
    let driver = ModbusTcpDriver::new("127.0.0.1:5020", 1);
    driver.connect().await.unwrap();
    
    // Test read
    let value = driver.read("holding.0", DataType::Real).await;
    assert!(value.is_ok());
    
    // Test write
    driver.write("holding.0", &Value::Real(42.5)).await.unwrap();
    
    // Verify
    let read_back = driver.read("holding.0", DataType::Real).await.unwrap();
    assert_eq!(read_back, Value::Real(42.5));
}
```

### 10.3 End-to-End Tests

```rust
#[tokio::test]
async fn test_full_variable_update_flow() {
    // Setup: Create server with simulator
    let server = TestServer::new().await;
    server.add_device(DeviceConfig {
        id: "sim1".into(),
        protocol: "simulator".into(),
        // ...
    }).await;
    
    // Test: WebSocket subscription
    let ws = connect_websocket("/ws").await;
    ws.send(Message::Subscribe { variable_ids: vec!["temp_01".into()] }).await;
    
    // Simulate variable change
    server.set_variable("temp_01", Value::Real(75.0)).await;
    
    // Verify WebSocket receives update
    let update = ws.recv::<WsResponse::VariableUpdate>().await;
    assert_eq!(update.variable_id, "temp_01");
    assert!(matches!(update.value, Value::Real(v) if (v - 75.0).abs() < 0.1));
}
```

## 11. Deployment

### 11.1 Build Process

```bash
# Build release version
cargo build --release

# Build frontend
cd frontend
npm install
npm run build
cd ..

# Package
mkdir -p dist
cp target/release/rust-scada dist/
cp -r frontend/dist dist/static
cp config/*.json dist/
```

### 11.2 Docker Support

```dockerfile
FROM rust:1.75 as builder
WORKDIR /build
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y libssl3 ca-certificates
COPY --from=builder /build/target/release/rust-scada /usr/local/bin/
COPY --from=builder /build/frontend/dist /var/www/static
COPY config/*.json /etc/rust-scada/
EXPOSE 8080
CMD ["rust-scada"]
```

### 11.3 Systemd Service

```ini
[Unit]
Description=RustSCADA HMI Server
After=network.target

[Service]
Type=simple
User=scada
Group=scada
WorkingDirectory=/opt/rust-scada
ExecStart=/opt/rust-scada/rust-scada --config /etc/rust-scada/config.json
Restart=on-failure
RestartSec=10

[Install]
WantedBy=multi-user.target
```

## 12. Monitoring & Observability

### 12.1 Metrics

```rust
pub struct Metrics {
    pub variables_total: IntGauge,
    pub variables_connected: IntGauge,
    pub alarms_active: IntGauge,
    pub alarms_unacknowledged: IntGauge,
    pub connection_errors_total: Counter,
    pub message_latency_ms: Histogram,
}
```

### 12.2 Health Checks

```rust
#[actix_web::get("/health")]
async fn health_check() -> impl Responder {
    HealthStatus {
        status: "healthy",
        version: env!("CARGO_PKG_VERSION"),
        uptime_seconds: start_time.elapsed().as_secs(),
        database: check_database().await,
        connections: active_connections(),
    }
}
```

### 12.3 Logging

```rust
use tracing::{info, warn, error};

info!("Starting RustSCADA v{}", env!("CARGO_PKG_VERSION"));
info!("Listening on {}:{}", config.host, config.port);
warn!("Variable {} quality changed to Bad", variable_id);
error!("Failed to connect to PLC {}: {}", device_id, err);
```
