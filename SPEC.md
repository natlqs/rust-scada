# RustSCADA - Product Requirements Document

## 1. Product Overview

**Product Name**: RustSCADA  
**Project Type**: Industrial Automation Software (SCADA/HMI)  
**Core Functionality**: A high-performance, cross-platform SCADA/HMI system built with Rust, featuring PLC communication, real-time visualization, data logging, alarm management, and web-based operator interfaces.  
**Target Users**: Industrial automation engineers, plant operators, system integrators, and OEM manufacturers

## 2. Architecture Overview

```
┌─────────────────────────────────────────────────────────────┐
│                     Web-Based UI (Frontend)                  │
│                   (React/TypeScript/WebSocket)               │
├─────────────────────────────────────────────────────────────┤
│                    Application Server (Rust)                 │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────┐  │
│  │ Data Process │  │ Alarm Engine │  │ Trend/Logging   │  │
│  │   Module     │  │              │  │     Module       │  │
│  └──────────────┘  └──────────────┘  └──────────────────┘  │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────┐  │
│  │  WebSocket   │  │   REST API   │  │ User Management │  │
│  │   Server     │  │              │  │                 │  │
│  └──────────────┘  └──────────────┘  └──────────────────┘  │
├─────────────────────────────────────────────────────────────┤
│                    Communication Layer                       │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────┐  │
│  │ Modbus TCP   │  │  OPC UA      │  │  Simulation      │  │
│  │   Driver     │  │  Client      │  │   Driver         │  │
│  └──────────────┘  └──────────────┘  └──────────────────┘  │
├─────────────────────────────────────────────────────────────┤
│                    Data Layer (SQLite)                       │
│           Alarms │ Trends │ Events │ Configuration          │
└─────────────────────────────────────────────────────────────┘
```

## 3. Core Modules Specification

### 3.1 PLC Communication Module

**Purpose**: Enable communication with various industrial devices (PLCs, sensors, actuators)

**Supported Protocols**:
- **Modbus TCP**: Industry-standard protocol for PLC communication
- **OPC UA**: Modern industrial communication standard
- **Simulation Driver**: Built-in simulator for testing/demo

**Technical Requirements**:
- Asynchronous connection management
- Automatic reconnection on connection loss
- Connection pooling for multiple devices
- Read/write access to process variables
- Variable polling with configurable scan rates (100ms - 60s)
- Data type conversion (BOOL, INT, DINT, REAL, STRING)

**Data Model**:
```rust
pub struct ProcessVariable {
    pub id: String,              // Unique identifier
    pub name: String,            // Human-readable name
    pub address: String,          // PLC memory address
    pub data_type: DataType,     // BOOL, INT, DINT, REAL, STRING
    pub value: Value,            // Current value
    pub quality: Quality,        // GOOD, BAD, UNCERTAIN
    pub timestamp: DateTime<Utc>,// Last update time
    pub scan_rate_ms: u32,       // Polling interval
}
```

### 3.2 Real-Time Data Processing Module

**Purpose**: Handle real-time data acquisition, transformation, and distribution

**Features**:
- Variable subscription system (pub/sub pattern)
- Data buffering for high-frequency updates
- Calculated/rederived variables (formulas)
- Data validation and range checking
- Change detection and event generation
- Data interpolation for trends

**Technical Requirements**:
- In-memory variable store with RwLock
- Event-driven updates to subscribers
- Configurable buffer sizes (1000-100000 samples)
- Data compression for storage
- Thread-safe concurrent access

### 3.3 HMI Visualization Engine

**Purpose**: Render dynamic process displays and operator interfaces

**Display Types**:
- **Process Displays**: Mimic diagrams showing plant/process overview
- **Faceplates**: Reusable component templates for equipment
- **Alarm Displays**: Alarm banners, lists, and acknowledgments
- **Trend Displays**: Real-time and historical trend charts
- **Navigation**: Tree-based project browser

**Widget Library**:
| Widget | Description | Dynamic Properties |
|--------|-------------|-------------------|
| Circle | Status indicator | fill_color, stroke_color |
| Rectangle | Static or dynamic container | fill_color, border, visibility |
| Line/Polyline | Process connections | stroke_color, points |
| Text | Labels and values | text, font_size, color |
| Bar | Horizontal/vertical bar | value, min, max, orientation |
| Gauge | Circular/semi-circular gauge | value, min, max, ranges |
| Button | Operator input | state, command, label |
| Slider | Analog input control | value, min, max |
| Trend Chart | Time-series display | pens, time_range |
| Table | Data grid | columns, rows, data_binding |

**Technical Requirements**:
- Web-based rendering using HTML5 Canvas/SVG
- Configurable via JSON/XAML-like format
- Support for animations and transitions
- Touch-friendly for HMI panels
- Vector graphics for scalability

### 3.4 Data Logging & Trends Module

**Purpose**: Record process data for historical analysis

**Features**:
- Cyclic data logging (time-based)
- Event-triggered logging (on value change)
- Configurable archive retention
- Trend display with multiple pens
- Data export (CSV, Excel)
- Online/offline trend viewing

**Data Model**:
```rust
pub struct TrendArchive {
    pub id: String,
    pub name: String,
    pub variables: Vec<String>,      // Variable IDs to log
    pub sample_interval_ms: u32,
    pub retention_days: u32,
    pub archive_path: String,
}

pub struct TrendSample {
    pub timestamp: DateTime<Utc>,
    pub values: HashMap<String, Value>,
}
```

**Storage**:
- SQLite database for metadata and indexes
- Binary files for high-volume time-series data
- Configurable compression (lz4, zstd)

### 3.5 Alarm Management Module

**Purpose**: Monitor process conditions and notify operators

**Alarm Types**:
- **Digital Alarms**: On/Off state changes
- **Analog Alarms**: Limit violations (HH, H, L, LL)
- **System Alarms**: Communication failures, software errors
- **Derived Alarms**: Based on calculated conditions

**Alarm States**:
```
INACTIVE → ACTIVE (unacknowledged) → ACTIVE (acknowledged) → INACTIVE
```

**Features**:
- Alarm priority levels (1-16)
- Alarm shelving (temporary suppression)
- Alarm filtering and sorting
- Alarm history logging
- Sound and visual notifications
- Alarm cycling for critical alarms

**Data Model**:
```rust
pub struct AlarmDefinition {
    pub id: String,
    pub name: String,
    pub variable_id: String,
    pub alarm_type: AlarmType,
    pub priority: u8,              // 1=highest, 16=lowest
    pub limits: Option<AlarmLimits>,
    pub message: String,
    pub actions: Vec<AlarmAction>, // Notify, log, execute
}

pub struct AlarmEvent {
    pub id: String,
    pub alarm_id: String,
    pub state: AlarmState,
    pub value: Value,
    pub timestamp: DateTime<Utc>,
    pub acknowledged_by: Option<String>,
    pub acknowledged_at: Option<DateTime<Utc>>,
}
```

### 3.6 Web-Based User Interface

**Purpose**: Provide modern, responsive operator interface

**Technology Stack**:
- **Frontend**: React 18+ with TypeScript
- **State Management**: Zustand (lightweight)
- **Charts**: Chart.js or ApexCharts
- **UI Components**: Custom industrial-grade components
- **Real-time**: WebSocket for live data
- **Build Tool**: Vite

**Screens**:
1. **Login Screen**: User authentication
2. **Project Explorer**: Tree navigation of displays
3. **Process Display**: Main runtime visualization
4. **Alarm Viewer**: Active and historical alarms
5. **Trend Viewer**: Real-time and historical trends
6. **System Status**: Communication diagnostics

**Technical Requirements**:
- WebSocket for real-time bidirectional communication
- Automatic reconnection with exponential backoff
- Responsive design (desktop, tablet, mobile)
- Dark/light theme support
- Internationalization (i18n) framework
- Role-based access control (RBAC)

### 3.7 User Management & Security

**Purpose**: Control access and track operator actions

**Features**:
- User authentication (local database)
- Role-based permissions (Operator, Engineer, Admin)
- Audit trail logging
- Session management
- Password policy enforcement

**Roles**:
| Role | Permissions |
|------|-------------|
| Operator | View displays, acknowledge alarms, enter setpoints |
| Engineer | Configure variables, modify alarms, create displays |
| Admin | User management, system configuration, firmware updates |

## 4. Data Storage

### 4.1 SQLite Database Schema

```sql
-- Variables and configuration
CREATE TABLE variables (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    address TEXT NOT NULL,
    data_type TEXT NOT NULL,
    scan_rate_ms INTEGER DEFAULT 1000,
    device_id TEXT,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Alarm definitions
CREATE TABLE alarm_definitions (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    variable_id TEXT NOT NULL,
    alarm_type TEXT NOT NULL,
    priority INTEGER DEFAULT 8,
    message TEXT,
    enabled INTEGER DEFAULT 1,
    FOREIGN KEY (variable_id) REFERENCES variables(id)
);

-- Alarm events
CREATE TABLE alarm_events (
    id TEXT PRIMARY KEY,
    alarm_id TEXT NOT NULL,
    state TEXT NOT NULL,
    value TEXT,
    timestamp TIMESTAMP NOT NULL,
    acknowledged_by TEXT,
    acknowledged_at TIMESTAMP,
    FOREIGN KEY (alarm_id) REFERENCES alarm_definitions(id)
);

-- Trend archives
CREATE TABLE trend_archives (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    sample_interval_ms INTEGER NOT NULL,
    retention_days INTEGER DEFAULT 30,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- Users
CREATE TABLE users (
    id TEXT PRIMARY KEY,
    username TEXT UNIQUE NOT NULL,
    password_hash TEXT NOT NULL,
    role TEXT NOT NULL,
    enabled INTEGER DEFAULT 1
);

-- Audit log
CREATE TABLE audit_log (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    user_id TEXT,
    action TEXT NOT NULL,
    details TEXT,
    timestamp TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);
```

## 5. Project Structure

```
rust-scada/
├── Cargo.toml                 # Rust workspace manifest
├── src/
│   ├── main.rs               # Application entry point
│   ├── lib.rs                # Library exports
│   ├── config/               # Configuration management
│   │   ├── mod.rs
│   │   ├── app_config.rs     # Application settings
│   │   └── device_config.rs  # Device/PLC configurations
│   ├── communication/        # PLC communication drivers
│   │   ├── mod.rs
│   │   ├── driver.rs         # Driver trait/interface
│   │   ├── modbus_tcp.rs     # Modbus TCP implementation
│   │   ├── opc_ua.rs         # OPC UA client
│   │   └── simulator.rs      # Built-in simulator
│   ├── data/                 # Real-time data processing
│   │   ├── mod.rs
│   │   ├── variable.rs       # Process variable types
│   │   ├── store.rs          # Variable store
│   │   └── subscription.rs  # Pub/sub system
│   ├── alarms/               # Alarm management
│   │   ├── mod.rs
│   │   ├── alarm.rs          # Alarm types and logic
│   │   ├── engine.rs         # Alarm processing engine
│   │   └── notifier.rs       # Alarm notifications
│   ├── trends/               # Data logging & trends
│   │   ├── mod.rs
│   │   ├── archive.rs        # Archive management
│   │   ├── logger.rs         # Data logging service
│   │   └── query.rs          # Trend data queries
│   ├── hmi/                   # HMI engine (server-side)
│   │   ├── mod.rs
│   │   ├── display.rs        # Display definitions
│   │   ├── widget.rs         # Widget types
│   │   └── renderer.rs       # Rendering engine
│   ├── web/                   # Web server
│   │   ├── mod.rs
│   │   ├── server.rs         # HTTP/WebSocket server
│   │   ├── api.rs            # REST API endpoints
│   │   └── ws_handler.rs     # WebSocket handler
│   ├── users/                # User management
│   │   ├── mod.rs
│   │   ├── user.rs           # User types
│   │   ├── auth.rs           # Authentication
│   │   └── rbac.rs           # Role-based access control
│   └── db/                    # Database layer
│       ├── mod.rs
│       ├── connection.rs     # SQLite connection pool
│       ├── schema.rs         # Database schema
│       └── migrations.rs     # Schema migrations
├── frontend/                  # Web UI (separate directory)
│   ├── package.json
│   ├── src/
│   │   ├── main.tsx
│   │   ├── App.tsx
│   │   ├── components/
│   │   │   ├── Login.tsx
│   │   │   ├── ProjectExplorer.tsx
│   │   │   ├── ProcessDisplay.tsx
│   │   │   ├── AlarmViewer.tsx
│   │   │   ├── TrendViewer.tsx
│   │   │   └── widgets/
│   │   │       ├── Circle.tsx
│   │   │       ├── Rectangle.tsx
│   │   │       ├── Text.tsx
│   │   │       ├── Bar.tsx
│   │   │       ├── Gauge.tsx
│   │   │       ├── Button.tsx
│   │   │       └── TrendChart.tsx
│   │   ├── stores/
│   │   │   ├── useAlarmStore.ts
│   │   │   ├── useVariableStore.ts
│   │   │   └── useAuthStore.ts
│   │   ├── services/
│   │   │   ├── api.ts
│   │   │   └── websocket.ts
│   │   └── styles/
│   │       └── globals.css
│   └── public/
│       └── index.html
├── tests/                     # Integration tests
├── examples/                  # Example configurations
├── docs/                      # Documentation
└── README.md
```

## 6. Technology Stack

### Backend (Rust)
| Crate | Version | Purpose |
|-------|---------|---------|
| tokio | 1.x | Async runtime |
| actix-web | 4.x | HTTP/WebSocket server |
| serde | 1.x | Serialization |
| rusqlite | 0.31 | SQLite database |
| modbus | 0.5 | Modbus TCP client |
| opcua | 0.15 | OPC UA client |
| chrono | 0.4 | Date/time handling |
| tracing | 0.1 | Logging/tracing |
| uuid | 1.x | Unique identifiers |
| argon2 | 0.5 | Password hashing |
| json5 | 0.4 | Configuration parsing |

### Frontend (TypeScript/React)
| Package | Version | Purpose |
|---------|---------|---------|
| react | 18.x | UI framework |
| typescript | 5.x | Type safety |
| zustand | 4.x | State management |
| react-router-dom | 6.x | Routing |
| chart.js | 4.x | Charting library |
| react-chartjs-2 | 5.x | Chart.js React bindings |
| lucide-react | 0.x | Icons |
| axios | 1.x | HTTP client |

## 7. Configuration

### Application Configuration (config.json)
```json
{
  "server": {
    "host": "0.0.0.0",
    "port": 8080,
    "tls_enabled": false,
    "tls_cert": null,
    "tls_key": null
  },
  "database": {
    "path": "./data/scada.db",
    "max_connections": 10
  },
  "logging": {
    "level": "info",
    "file": "./logs/scada.log",
    "max_size_mb": 100
  },
  "devices": [
    {
      "id": "plc1",
      "name": "Main PLC",
      "protocol": "modbus_tcp",
      "address": "192.168.1.100:502",
      "enabled": true,
      "default_scan_rate_ms": 1000
    },
    {
      "id": "sim1",
      "name": "Simulator",
      "protocol": "simulator",
      "enabled": true
    }
  ],
  "variables": [
    {
      "id": "temp_01",
      "name": "Temperature Tank 1",
      "device_id": "sim1",
      "address": "holding.0",
      "data_type": "REAL",
      "scan_rate_ms": 500
    }
  ],
  "alarms": [
    {
      "id": "temp_high",
      "name": "High Temperature Alarm",
      "variable_id": "temp_01",
      "alarm_type": "HIGH",
      "limit": 80.0,
      "priority": 1,
      "message": "Temperature exceeded 80°C"
    }
  ]
}
```

## 8. API Specification

### REST API Endpoints

#### Authentication
| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | /api/auth/login | User login |
| POST | /api/auth/logout | User logout |
| GET | /api/auth/me | Get current user |

#### Variables
| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | /api/variables | List all variables |
| GET | /api/variables/{id} | Get variable details |
| PUT | /api/variables/{id}/value | Write variable value |
| GET | /api/variables/{id}/history | Get variable history |

#### Alarms
| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | /api/alarms | List alarm definitions |
| GET | /api/alarms/active | Get active alarms |
| POST | /api/alarms/{id}/ack | Acknowledge alarm |
| GET | /api/alarms/history | Get alarm history |

#### Trends
| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | /api/trends | List trend archives |
| GET | /api/trends/{id}/data | Get trend data |
| POST | /api/trends/export | Export trend data |

#### Displays
| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | /api/displays | List displays |
| GET | /api/displays/{id} | Get display definition |
| GET | /api/displays/{id}/preview | Get preview image |

### WebSocket Protocol

**Connection**: `ws://host:port/ws`

**Message Format**:
```json
{
  "type": "message_type",
  "payload": { ... },
  "timestamp": "2024-01-01T00:00:00Z"
}
```

**Message Types**:
| Type | Direction | Description |
|------|-----------|-------------|
| subscribe | Client→Server | Subscribe to variable updates |
| unsubscribe | Client→Server | Unsubscribe from variables |
| variable_update | Server→Client | Variable value changed |
| alarm_update | Server→Client | Alarm state changed |
| write_value | Client→Server | Write to variable |
| write_result | Server→Client | Write operation result |
| heartbeat | Both | Keep-alive ping/pong |

## 9. Development Phases

### Phase 1: Core Foundation (Week 1-2)
- Project setup and workspace configuration
- Database schema and migrations
- Basic configuration loading
- Logging infrastructure
- Variable store implementation

### Phase 2: Communication Layer (Week 3-4)
- Driver trait and architecture
- Modbus TCP driver implementation
- Simulator driver for testing
- OPC UA driver (optional for MVP)
- Connection management and reconnection logic

### Phase 3: Data Processing (Week 5-6)
- Real-time variable updates
- Pub/sub system
- Data validation
- Change detection
- Event generation

### Phase 4: Alarm System (Week 7-8)
- Alarm definitions and configuration
- Alarm processing engine
- Alarm notifications (WebSocket push)
- Alarm acknowledgment workflow
- Alarm history logging

### Phase 5: Trend & Logging (Week 9-10)
- Archive configuration
- Cyclic data logger
- Event-triggered logging
- Trend data storage
- Data export functionality

### Phase 6: Web Server (Week 11-12)
- HTTP server setup
- REST API implementation
- WebSocket server
- Authentication endpoints
- Static file serving

### Phase 7: Frontend Development (Week 13-16)
- Project setup (Vite + React + TypeScript)
- Authentication UI
- Project explorer
- Process display renderer
- Widget library implementation
- Alarm viewer
- Trend viewer
- Real-time data integration

### Phase 8: Integration & Testing (Week 17-18)
- End-to-end integration testing
- Performance testing
- Error handling and recovery
- Documentation
- Demo example

## 10. Success Criteria

### Functional Requirements
- [ ] Successful communication with Modbus TCP devices
- [ ] Real-time variable updates displayed within 100ms
- [ ] Alarms triggered correctly based on variable values
- [ ] Trend data recorded and displayed accurately
- [ ] User authentication working with role-based access
- [ ] Web interface accessible from modern browsers

### Non-Functional Requirements
- [ ] Application starts within 5 seconds
- [ ] Handles 1000+ variables without performance degradation
- [ ] Memory usage under 200MB for typical configuration
- [ ] Graceful handling of network interruptions
- [ ] Comprehensive error logging for diagnostics

### Testing Requirements
- [ ] Unit tests for core business logic (>80% coverage)
- [ ] Integration tests for communication drivers
- [ ] WebSocket connection tests
- [ ] Frontend component tests
- [ ] End-to-end scenario testing

## 11. Future Enhancements (Post-MVP)

- Redundant communication paths
- Recipe management and execution
- Report generation
- Mobile application
- Cloud integration
- Edge computing support
- Advanced analytics and ML
- Multi-site/multi-server architecture
- BACnet, KNX, EtherNet/IP drivers
- Custom widget development SDK
