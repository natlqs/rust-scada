#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Arc;
use std::time::Duration;
use tokio::time::interval;
use tracing;

use rust_scada_lib::core::engine::ScadaEngine;
use rust_scada_lib::core::tag::{Tag, AlarmDefinition, AlarmCondition, AlarmPriority};
use rust_scada_lib::core::value::{DataType, Value};
use rust_scada_lib::core::quality::Quality;
use rust_scada_lib::drivers::{SimulatorDriver, Driver, DeviceConfig, trait_def::ReadRequest};

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter("rust_scada=debug")
        .init();

    tracing::info!("========================================");
    tracing::info!("  RustSCADA v3.0 - Next Generation");
    tracing::info!("  Native Desktop SCADA/HMI System");
    tracing::info!("========================================");

    let rt = tokio::runtime::Runtime::new().expect("Failed to create Tokio runtime");
    rt.block_on(async {
        run_application().await;
    });
}

async fn run_application() {
    let engine = Arc::new(ScadaEngine::new());

    setup_demo_project(&engine).await;

    let engine_clone = engine.clone();
    tokio::spawn(async move {
        run_simulator(engine_clone).await;
    });

    let engine_clone = engine.clone();
    tokio::spawn(async move {
        run_system_monitor(engine_clone).await;
    });

    let engine_clone = engine.clone();
    tokio::spawn(async move {
        run_web_server(engine_clone).await;
    });

    tracing::info!("System running. Press Ctrl+C to exit.");

    tokio::signal::ctrl_c().await.expect("Failed to listen for Ctrl+C");
    tracing::info!("Shutting down...");
}

async fn setup_demo_project(engine: &ScadaEngine) {
    tracing::info!("Setting up demo project...");

    let tags = vec![
        ("Temperature", "Process Temperature", DataType::Real, "sim:temp", "°C", 0.0, 100.0),
        ("Pressure", "Hydraulic Pressure", DataType::Real, "sim:press", "bar", 0.0, 20.0),
        ("MotorSpeed", "Conveyor Motor Speed", DataType::DInt, "sim:speed", "rpm", 0.0, 2000.0),
        ("SystemRunning", "System Status", DataType::Bool, "sim:running", "", 0.0, 1.0),
        ("FlowRate", "Main Pipe Flow Rate", DataType::Real, "sim:flow", "L/min", 0.0, 100.0),
        ("TankLevel", "Storage Tank Level", DataType::Real, "sim:tank", "%", 0.0, 100.0),
        ("ValvePosition", "Control Valve Position", DataType::Real, "sim:valve", "%", 0.0, 100.0),
        ("PowerConsumption", "Total Power Consumption", DataType::Real, "sim:power", "kW", 0.0, 1000.0),
        ("Vibration", "Machine Vibration", DataType::Real, "sim:vibration", "mm/s", 0.0, 10.0),
        ("PHLevel", "Process pH Level", DataType::Real, "sim:ph", "pH", 0.0, 14.0),
        ("ProductionCounter", "Production Count", DataType::DWord, "sim:counter", "pcs", 0.0, 1000000.0),
    ];

    let mut tag_ids = Vec::new();
    for (name, desc, data_type, address, unit, min, max) in tags {
        let mut tag = Tag::new(
            name.to_string(),
            desc.to_string(),
            data_type,
            address.to_string(),
            "simulator".to_string(),
        );
        tag.scan_rate_ms = 500;
        tag.engineering_unit = Some(unit.to_string());
        tag.scale_min = Some(min);
        tag.scale_max = Some(max);
        tag.display_precision = Some(2);
        tag.group = Some("Process".to_string());

        let id = tag.id.clone();
        engine.tags.insert(tag);
        tag_ids.push((name.to_string(), id.clone()));
        tracing::info!("  Created tag: {} -> {}", name, id);
    }

    let temp_id = tag_ids.iter().find(|(n, _)| n == "Temperature").map(|(_, id)| id.clone()).unwrap();
    let level_id = tag_ids.iter().find(|(n, _)| n == "TankLevel").map(|(_, id)| id.clone()).unwrap();
    let press_id = tag_ids.iter().find(|(n, _)| n == "Pressure").map(|(_, id)| id.clone()).unwrap();
    let vib_id = tag_ids.iter().find(|(n, _)| n == "Vibration").map(|(_, id)| id.clone()).unwrap();

    engine.add_alarm(AlarmDefinition {
        id: "temp_high".to_string(),
        name: "High Temperature".to_string(),
        tag_id: temp_id.clone(),
        condition: AlarmCondition::High { limit: 75.0 },
        priority: AlarmPriority::High,
        enabled: true,
        acknowledgement_required: true,
        message: "Temperature exceeds 75°C!".to_string(),
        sound_enabled: true,
        auto_acknowledge_after_sec: None,
    });

    engine.add_alarm(AlarmDefinition {
        id: "temp_critical".to_string(),
        name: "Critical Temperature".to_string(),
        tag_id: temp_id,
        condition: AlarmCondition::HighHigh { limit: 90.0 },
        priority: AlarmPriority::Emergency,
        enabled: true,
        acknowledgement_required: true,
        message: "CRITICAL: Temperature exceeds 90°C!".to_string(),
        sound_enabled: true,
        auto_acknowledge_after_sec: None,
    });

    engine.add_alarm(AlarmDefinition {
        id: "level_low".to_string(),
        name: "Low Tank Level".to_string(),
        tag_id: level_id,
        condition: AlarmCondition::Low { limit: 20.0 },
        priority: AlarmPriority::Medium,
        enabled: true,
        acknowledgement_required: true,
        message: "Tank level below 20%!".to_string(),
        sound_enabled: false,
        auto_acknowledge_after_sec: Some(300),
    });

    engine.add_alarm(AlarmDefinition {
        id: "press_critical".to_string(),
        name: "Critical Pressure".to_string(),
        tag_id: press_id,
        condition: AlarmCondition::High { limit: 16.0 },
        priority: AlarmPriority::Critical,
        enabled: true,
        acknowledgement_required: true,
        message: "Pressure critical - above 16 bar!".to_string(),
        sound_enabled: true,
        auto_acknowledge_after_sec: None,
    });

    engine.add_alarm(AlarmDefinition {
        id: "vibration_high".to_string(),
        name: "High Vibration".to_string(),
        tag_id: vib_id,
        condition: AlarmCondition::High { limit: 5.0 },
        priority: AlarmPriority::High,
        enabled: true,
        acknowledgement_required: true,
        message: "Machine vibration exceeds 5 mm/s!".to_string(),
        sound_enabled: true,
        auto_acknowledge_after_sec: None,
    });

    tracing::info!("Demo project setup complete. {} tags, {} alarms.", engine.tags.count(), engine.get_alarms().len());
}

async fn run_simulator(engine: Arc<ScadaEngine>) {
    let mut sim = SimulatorDriver::new();
    let mut sim_config = DeviceConfig::default();
    sim_config.id = "simulator".to_string();
    sim_config.name = "Demo Simulator".to_string();
    sim_config.protocol = "Simulator".to_string();

    if let Err(e) = sim.initialize(sim_config).await {
        tracing::error!("Failed to initialize simulator: {}", e);
        return;
    }
    if let Err(e) = sim.connect().await {
        tracing::error!("Failed to connect simulator: {}", e);
        return;
    }

    tracing::info!("Simulator connected successfully");

    let tag_ids: Vec<_> = engine.tags.get_all().iter().map(|t| t.id.clone()).collect();

    let mut ticker = interval(Duration::from_millis(100));
    loop {
        ticker.tick().await;
        sim.tick(0.1);

        for tag_id in &tag_ids {
            if let Some(tag) = engine.tags.get(tag_id) {
                let req = ReadRequest {
                    address: tag.address.clone(),
                    data_type: tag.data_type.clone(),
                    count: None,
                };

                match sim.read(req).await {
                    Ok(result) => {
                        engine.update_tag(tag_id, result.value, result.quality);
                    }
                    Err(e) => {
                        tracing::warn!("Simulator read error for {}: {}", tag.name, e);
                        engine.update_tag(tag_id, tag.data_type.default_value(), Quality::Bad);
                    }
                }
            }
        }
    }
}

async fn run_system_monitor(engine: Arc<ScadaEngine>) {
    let mut ticker = interval(Duration::from_secs(5));
    loop {
        ticker.tick().await;
        engine.emit_system_status();
    }
}

async fn run_web_server(engine: Arc<ScadaEngine>) {
    use axum::{
        extract::State,
        routing::{get, post},
        Router,
        Json,
        http::StatusCode,
    };
    use axum::response::sse::{Event, KeepAlive, Sse};
    use futures::stream::Stream;
    use std::convert::Infallible;
    use tower_http::cors::{CorsLayer, Any};

    #[derive(Clone)]
    struct AppState {
        engine: Arc<ScadaEngine>,
    }

    let state = AppState { engine };

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .route("/", get(serve_dashboard))
        .route("/api/v1/health", get(get_health))
        .route("/api/v1/tags", get(get_tags))
        .route("/api/v1/tags/:id", get(get_tag))
        .route("/api/v1/tags/:id/write", post(write_tag))
        .route("/api/v1/alarms", get(get_alarms))
        .route("/api/v1/alarms/active", get(get_active_alarms))
        .route("/api/v1/alarms/:id/ack", post(ack_alarm))
        .route("/api/v1/events", get(sse_events))
        .route("/api/v1/status", get(get_status))
        .with_state(state)
        .layer(cors);

    let addr: std::net::SocketAddr = ([0, 0, 0, 0], 8080).into();
    tracing::info!("Web server listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();

    async fn serve_dashboard() -> axum::response::Html<&'static str> {
        axum::response::Html(DASHBOARD_HTML)
    }

    async fn get_health() -> Json<serde_json::Value> {
        Json(serde_json::json!({
            "status": "ok",
            "version": "3.0.0",
            "name": "RustSCADA"
        }))
    }

    async fn get_tags(State(state): State<AppState>) -> Json<Vec<Tag>> {
        Json(state.engine.tags.get_all())
    }

    async fn get_tag(
        State(state): State<AppState>,
        axum::extract::Path(id): axum::extract::Path<String>,
    ) -> Result<Json<Tag>, StatusCode> {
        let tag_id = rust_scada_lib::core::tag::TagId::from_str(&id).map_err(|_| StatusCode::BAD_REQUEST)?;
        state.engine.tags.get(&tag_id)
            .map(Json)
            .ok_or(StatusCode::NOT_FOUND)
    }

    async fn write_tag(
        State(state): State<AppState>,
        axum::extract::Path(id): axum::extract::Path<String>,
        Json(req): Json<serde_json::Value>,
    ) -> Result<Json<serde_json::Value>, StatusCode> {
        let tag_id = rust_scada_lib::core::tag::TagId::from_str(&id).map_err(|_| StatusCode::BAD_REQUEST)?;

        if let Some(value) = req.get("value") {
            let val = if value.is_boolean() {
                Value::Bool(value.as_bool().unwrap())
            } else if value.is_u64() {
                Value::UInt(value.as_u64().unwrap())
            } else if value.is_i64() {
                Value::Int(value.as_i64().unwrap())
            } else if value.is_f64() {
                Value::Real(value.as_f64().unwrap())
            } else {
                Value::String(value.as_str().unwrap_or("").to_string())
            };

            state.engine.write_tag(&tag_id, val).map_err(|_| StatusCode::BAD_REQUEST)?;
        }

        Ok(Json(serde_json::json!({"success": true})))
    }

    async fn get_alarms(State(state): State<AppState>) -> Json<Vec<AlarmDefinition>> {
        Json(state.engine.get_alarms())
    }

    async fn get_active_alarms(State(state): State<AppState>) -> Json<Vec<rust_scada_lib::core::tag::AlarmEvent>> {
        Json(state.engine.get_active_alarms())
    }

    async fn ack_alarm(
        State(state): State<AppState>,
        axum::extract::Path(id): axum::extract::Path<String>,
        Json(req): Json<serde_json::Value>,
    ) -> Result<Json<serde_json::Value>, StatusCode> {
        let user = req.get("user").and_then(|u| u.as_str()).unwrap_or("operator");
        let notes = req.get("notes").and_then(|n| n.as_str()).map(|s| s.to_string());

        match state.engine.acknowledge_alarm(&id, user, notes) {
            Ok(_) => Ok(Json(serde_json::json!({"success": true}))),
            Err(_) => Err(StatusCode::BAD_REQUEST),
        }
    }

    async fn sse_events(
        State(state): State<AppState>,
    ) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
        let mut rx = state.engine.subscribe();

        let stream = async_stream::stream! {
            loop {
                match rx.recv().await {
                    Ok(event) => {
                        if let Ok(json) = serde_json::to_string(&event) {
                            yield Ok(Event::default().data(json));
                        }
                    }
                    Err(_) => break,
                }
            }
        };

        Sse::new(stream).keep_alive(KeepAlive::default())
    }

    async fn get_status(State(state): State<AppState>) -> Json<serde_json::Value> {
        let status = state.engine.system_status();
        Json(serde_json::json!({
            "connected_devices": status.connected_devices,
            "total_tags": status.total_tags,
            "active_alarms": status.active_alarms,
            "health": format!("{:?}", status.health),
        }))
    }
}

const DASHBOARD_HTML: &str = r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>RustSCADA v3.0 - Next Generation SCADA</title>
    <style>
        * { margin: 0; padding: 0; box-sizing: border-box; }
        body { font-family: 'Segoe UI', system-ui, sans-serif; background: #0a0f1e; color: #e0e6ed; min-height: 100vh; }
        .header { background: #111827; border-bottom: 1px solid #1e2d4a; padding: 16px 24px; display: flex; justify-content: space-between; align-items: center; }
        .logo { display: flex; align-items: center; gap: 12px; font-size: 22px; font-weight: 700; color: #00d9ff; }
        .logo-icon { width: 36px; height: 36px; background: linear-gradient(135deg, #00d9ff, #00ff88); border-radius: 10px; display: flex; align-items: center; justify-content: center; font-size: 18px; }
        .status-bar { display: flex; align-items: center; gap: 20px; font-size: 13px; }
        .status-item { display: flex; align-items: center; gap: 6px; }
        .status-dot { width: 8px; height: 8px; border-radius: 50%; }
        .status-online { background: #22c55e; animation: pulse 2s infinite; }
        .status-warning { background: #f59e0b; }
        .status-critical { background: #ef4444; animation: pulse 1s infinite; }
        @keyframes pulse { 0%, 100% { opacity: 1; } 50% { opacity: 0.4; } }
        .container { display: flex; height: calc(100vh - 65px); }
        .sidebar { width: 240px; background: #111827; border-right: 1px solid #1e2d4a; padding: 16px; }
        .nav-section { margin-bottom: 20px; }
        .nav-title { font-size: 11px; text-transform: uppercase; color: #64748b; letter-spacing: 1px; margin-bottom: 8px; padding-left: 8px; }
        .nav-item { display: flex; align-items: center; gap: 10px; padding: 10px 12px; border-radius: 8px; color: #94a3b8; cursor: pointer; transition: all 0.2s; margin-bottom: 2px; font-size: 14px; }
        .nav-item:hover, .nav-item.active { background: #1e2d4a; color: #00d9ff; }
        .main { flex: 1; padding: 20px; overflow-y: auto; }
        .stats-grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 16px; margin-bottom: 20px; }
        .stat-card { background: #111827; border: 1px solid #1e2d4a; border-radius: 12px; padding: 20px; display: flex; align-items: center; gap: 14px; }
        .stat-icon { width: 44px; height: 44px; border-radius: 10px; display: flex; align-items: center; justify-content: center; font-size: 20px; }
        .stat-value { font-size: 26px; font-weight: 700; }
        .stat-label { font-size: 12px; color: #64748b; }
        .panel { background: #111827; border: 1px solid #1e2d4a; border-radius: 12px; margin-bottom: 20px; overflow: hidden; }
        .panel-header { padding: 14px 18px; border-bottom: 1px solid #1e2d4a; display: flex; justify-content: space-between; align-items: center; }
        .panel-header h2 { font-size: 15px; font-weight: 600; }
        .live-badge { display: flex; align-items: center; gap: 6px; font-size: 11px; color: #22c55e; font-weight: 600; }
        .live-dot { width: 6px; height: 6px; border-radius: 50%; background: #22c55e; animation: pulse 1.5s infinite; }
        .tags-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(260px, 1fr)); gap: 14px; padding: 16px; }
        .tag-card { background: #0a0f1e; border: 1px solid #1e2d4a; border-radius: 10px; padding: 14px; transition: all 0.2s; }
        .tag-card:hover { border-color: #00d9ff40; }
        .tag-header { display: flex; align-items: center; gap: 8px; margin-bottom: 10px; }
        .tag-icon { width: 32px; height: 32px; border-radius: 8px; display: flex; align-items: center; justify-content: center; font-size: 14px; }
        .tag-name { font-weight: 600; font-size: 13px; }
        .tag-value { font-size: 28px; font-weight: 700; margin: 6px 0; }
        .tag-unit { font-size: 13px; color: #64748b; margin-left: 4px; }
        .tag-footer { display: flex; justify-content: space-between; align-items: center; font-size: 11px; color: #64748b; }
        .quality { padding: 2px 8px; border-radius: 4px; font-weight: 600; font-size: 10px; }
        .quality-Good { background: #22c55e20; color: #22c55e; }
        .quality-Bad { background: #ef444420; color: #ef4444; }
        .quality-Uncertain { background: #f59e0b20; color: #f59e0b; }
        .alarm-banner { background: #ef444420; border: 1px solid #ef444440; border-radius: 8px; padding: 12px 16px; margin-bottom: 16px; display: flex; align-items: center; gap: 12px; }
        .alarm-banner.critical { background: #dc262620; border-color: #dc262640; }
        .alarm-banner.warning { background: #f59e0b20; border-color: #f59e0b40; }
        .alarm-banner.info { background: #3b82f620; border-color: #3b82f640; }
        .alarm-count { font-size: 24px; font-weight: 700; }
        .alarm-text { font-size: 13px; }
        .loading { text-align: center; padding: 40px; color: #64748b; }
        @media (max-width: 1200px) { .stats-grid { grid-template-columns: repeat(2, 1fr); } }
        @media (max-width: 768px) { .stats-grid { grid-template-columns: 1fr; } .sidebar { display: none; } }
    </style>
</head>
<body>
    <header class="header">
        <div class="logo"><div class="logo-icon">⚡</div> RustSCADA <span style="color:#64748b;font-size:14px;font-weight:400;">v3.0</span></div>
        <div class="status-bar">
            <div class="status-item"><div class="status-dot status-online"></div> System Online</div>
            <div class="status-item"><span id="tagCount">--</span> Tags</div>
            <div class="status-item"><span id="alarmCount" style="color:#ef4444;font-weight:600;">--</span> Alarms</div>
            <div class="status-item"><span id="updateRate">--</span> upd/s</div>
        </div>
    </header>
    <div class="container">
        <aside class="sidebar">
            <div class="nav-section">
                <div class="nav-title">Views</div>
                <div class="nav-item active">📊 Dashboard</div>
                <div class="nav-item">🎨 HMI Designer</div>
                <div class="nav-item">📈 Trends</div>
                <div class="nav-item">🔔 Alarms</div>
            </div>
            <div class="nav-section">
                <div class="nav-title">Configuration</div>
                <div class="nav-item">🏷️ Tags</div>
                <div class="nav-item">🔌 Devices</div>
                <div class="nav-item">⚙️ Settings</div>
            </div>
        </aside>
        <main class="main">
            <div id="alarmBanner"></div>
            <div class="stats-grid">
                <div class="stat-card">
                    <div class="stat-icon" style="background:#00d9ff10;color:#00d9ff;">📡</div>
                    <div><div class="stat-value" id="statTags">--</div><div class="stat-label">Active Tags</div></div>
                </div>
                <div class="stat-card">
                    <div class="stat-icon" style="background:#22c55e10;color:#22c55e;">✅</div>
                    <div><div class="stat-value" id="statGood" style="color:#22c55e;">--</div><div class="stat-label">Good Quality</div></div>
                </div>
                <div class="stat-card">
                    <div class="stat-icon" style="background:#a855f710;color:#a855f7;">🔌</div>
                    <div><div class="stat-value" id="statDevices">1</div><div class="stat-label">Connected Devices</div></div>
                </div>
                <div class="stat-card">
                    <div class="stat-icon" style="background:#f59e0b10;color:#f59e0b;">⚡</div>
                    <div><div class="stat-value" id="statRate">--</div><div class="stat-label">Updates/sec</div></div>
                </div>
            </div>
            <div class="panel">
                <div class="panel-header">
                    <h2>Process Values</h2>
                    <div class="live-badge"><div class="live-dot"></div> LIVE</div>
                </div>
                <div class="tags-grid" id="tagsGrid"><div class="loading">Loading tags...</div></div>
            </div>
        </main>
    </div>
    <script>
        const API = '/api/v1';
        let updateCount = 0;
        let lastCountTime = Date.now();
        let tagsCache = [];

        const TAG_ICONS = {
            temp: { icon: '🌡️', bg: '#ef444410', color: '#ef4444' },
            press: { icon: '⚙️', bg: '#f59e0b10', color: '#f59e0b' },
            speed: { icon: '⚡', bg: '#a855f710', color: '#a855f7' },
            motor: { icon: '🔌', bg: '#22c55e10', color: '#22c55e' },
            running: { icon: '💻', bg: '#00d9ff10', color: '#00d9ff' },
            system: { icon: '💻', bg: '#00d9ff10', color: '#00d9ff' },
            flow: { icon: '💧', bg: '#3b82f610', color: '#3b82f6' },
            level: { icon: '📏', bg: '#8b5cf610', color: '#8b5cf6' },
            tank: { icon: '🛢️', bg: '#f9731610', color: '#f97316' },
            valve: { icon: '🔧', bg: '#06b6d410', color: '#06b6d4' },
            power: { icon: '⚡', bg: '#eab30810', color: '#eab308' },
            vibration: { icon: '📳', bg: '#ec489910', color: '#ec4899' },
            ph: { icon: '🧪', bg: '#14b8a610', color: '#14b8a6' },
            counter: { icon: '🔢', bg: '#6366f110', color: '#6366f1' },
        };

        function getTagStyle(name) {
            const l = name.toLowerCase();
            for (const [k, v] of Object.entries(TAG_ICONS)) {
                if (l.includes(k)) return v;
            }
            return { icon: '📊', bg: '#64748b10', color: '#64748b' };
        }

        function unwrapValue(v) {
            if (v === null || v === undefined) return null;
            if (typeof v === 'object' && v !== null && 'value' in v) return v.value;
            return v;
        }

        async function fetchTags() {
            try {
                const res = await fetch(API + '/tags');
                tagsCache = await res.json();
                document.getElementById('tagCount').textContent = tagsCache.length;
                document.getElementById('statTags').textContent = tagsCache.length;
                const goodCount = tagsCache.filter(t => t.current_value?.quality === 'Good').length;
                document.getElementById('statGood').textContent = goodCount;
                renderTags(tagsCache);
            } catch(e) {
                document.getElementById('tagsGrid').innerHTML = '<div class="loading">Connecting to server...</div>';
            }
        }

        async function fetchAlarms() {
            try {
                const res = await fetch(API + '/alarms/active');
                const alarms = await res.json();
                document.getElementById('alarmCount').textContent = alarms.length;
                renderAlarmBanner(alarms);
            } catch(e) {}
        }

        function renderAlarmBanner(alarms) {
            const banner = document.getElementById('alarmBanner');
            if (alarms.length === 0) {
                banner.innerHTML = '';
                return;
            }
            const critical = alarms.filter(a => a.state === 'ACTIVE_UNACKNOWLEDGED').length;
            const level = critical > 0 ? 'critical' : 'warning';
            banner.innerHTML = `<div class="alarm-banner ${level}">
                <span class="alarm-count">${alarms.length}</span>
                <span class="alarm-text">Active Alarms (${critical} unacknowledged)</span>
            </div>`;
        }

        function renderTags(tags) {
            if (!tags.length) {
                document.getElementById('tagsGrid').innerHTML = '<div class="loading">No tags configured</div>';
                return;
            }
            document.getElementById('tagsGrid').innerHTML = tags.map(t => {
                const style = getTagStyle(t.name);
                const raw = unwrapValue(t.current_value?.value);
                let val = '—';
                if (raw !== null && raw !== undefined) {
                    if (typeof raw === 'number') val = Number(raw).toFixed(2);
                    else if (typeof raw === 'boolean') val = raw ? 'ON' : 'OFF';
                    else if (typeof raw === 'string') val = raw;
                    else val = String(raw);
                }
                const quality = t.current_value?.quality || 'Bad';
                const color = quality === 'Good' ? style.color : quality === 'Bad' ? '#ef4444' : '#f59e0b';
                const unit = t.engineering_unit || '';
                return `<div class="tag-card">
                    <div class="tag-header">
                        <div class="tag-icon" style="background:${style.bg}">${style.icon}</div>
                        <span class="tag-name">${t.name}</span>
                    </div>
                    <div class="tag-value" style="color:${color}">${val}${unit ? '<span class="tag-unit">' + unit + '</span>' : ''}</div>
                    <div class="tag-footer">
                        <span class="quality quality-${quality}">${quality}</span>
                        <span>${t.current_value?.timestamp ? new Date(t.current_value.timestamp).toLocaleTimeString() : '--'}</span>
                    </div>
                </div>`;
            }).join('');
        }

        function setupSSE() {
            const es = new EventSource(API + '/events');
            es.onmessage = (e) => {
                try {
                    const data = JSON.parse(e.data);
                    updateCount++;
                    if (data.event_type === 'TagUpdated') {
                        const tag = tagsCache.find(t => t.id === data.tag_id);
                        if (tag && tag.current_value) {
                            tag.current_value.value = data.value;
                            tag.current_value.quality = data.quality;
                            tag.current_value.timestamp = data.timestamp;
                        }
                    }
                    if (data.event_type === 'AlarmTriggered' || data.event_type === 'AlarmCleared') {
                        fetchAlarms();
                    }
                } catch {}
            };
            es.onerror = () => { setTimeout(setupSSE, 3000); };
        }

        setInterval(() => {
            const now = Date.now();
            const rate = (updateCount / ((now - lastCountTime) / 1000)).toFixed(1);
            document.getElementById('updateRate').textContent = rate;
            document.getElementById('statRate').textContent = rate;
            updateCount = 0;
            lastCountTime = now;
        }, 1000);

        fetchTags();
        fetchAlarms();
        setupSSE();
        setInterval(fetchTags, 2000);
        setInterval(fetchAlarms, 3000);
    </script>
</body>
</html>"#;
