# RustSCADA - Industrial SCADA/HMI System

A high-performance, modern SCADA (Supervisory Control and Data Acquisition) and HMI (Human-Machine Interface) system built with Rust and React.

## Features
- Real-time data acquisition and processing
- Web-based HMI dashboard
- Modbus TCP communication support
- Alarm management with priority levels
- Historical trend logging and visualization
- User authentication and authorization
- SQLite database for persistent storage
- WebSocket support for real-time updates

## Project Structure
```
rust-scada/
├── src/                     # Rust backend source code
│   ├── alarms/             # Alarm management engine
│   ├── communication/      # PLC communication drivers (Modbus TCP, Simulator)
│   ├── config/             # Application configuration
│   ├── data/               # Real-time data store and subscriptions
│   ├── db/                 # SQLite database layer
│   ├── trends/             # Trend logging and archives
│   ├── users/              # User authentication
│   ├── web/                # Web server, REST API, WebSocket handler
│   ├── main.rs             # Application entry point
│   └── lib.rs              # Library exports
├── frontend/               # React/TypeScript frontend
│   ├── src/
│   │   ├── components/     # React components
│   │   ├── services/       # API and WebSocket services
│   │   ├── stores/         # Zustand state management
│   │   └── styles/         # Global styles
│   ├── index.html
│   ├── package.json
│   └── vite.config.ts
├── Cargo.toml              # Rust dependencies
├── SPEC.md                 # Product requirements specification
└── ARCHITECTURE.md         # Technical architecture design
```

## Setup Instructions

### Prerequisites
1. **Rust (with Cargo)**: Install from https://rustup.rs/
2. **Node.js (with npm)**: Install from https://nodejs.org/ (LTS version recommended)

### Step 1: Clone or Navigate to the Project
```bash
cd b:\CODE\rust\rust-scada
```

### Step 2: Install Frontend Dependencies
```bash
cd frontend
npm install
```

### Step 3: Build the Frontend
```bash
npm run build
```

### Step 4: Build and Run the Rust Backend
```bash
cd ..
cargo run
```

### Step 5: Access the Application
Open your browser and navigate to http://localhost:8080

### Default Credentials
For demonstration purposes, use these default credentials:
- Username: `admin`
- Password: `admin123`

Or:
- Username: `operator`
- Password: `operator123`

## Development Workflow

### Frontend Development (with Hot Reload)
If you want to develop the frontend with hot module replacement:
1. Open a new terminal and run:
   ```bash
   cd frontend
   npm run dev
   ```
2. The frontend will be available at http://localhost:3000
3. Vite will proxy API and WebSocket requests to http://localhost:8080

### Backend Development
1. Make changes to the Rust source files
2. Rebuild and run with:
   ```bash
   cargo run
   ```

## Configuration
The application can be configured via:
- Environment variables
- Configuration files (see `src/config/app_config.rs`)

## Communication Drivers
- **Simulator**: Built-in simulator driver for testing (default)
- **Modbus TCP**: Connect to real PLC devices via Modbus TCP

## License
MIT or Apache-2.0
