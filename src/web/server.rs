pub mod api;
pub mod ws_handler;

pub use api::*;
pub use ws_handler::*;

use actix::{Actor, StreamHandler};
use actix_web::{web, App, HttpRequest, HttpResponse, HttpServer};
use actix_web_actors::ws;
use std::sync::Arc;
use std::time::Duration;
use crate::AppState;

pub struct WebServer {
    config: crate::config::ServerConfig,
}

impl WebServer {
    pub fn new(config: crate::config::ServerConfig) -> Self {
        Self { config }
    }

    pub async fn start(&self, state: web::Data<AppState>) -> std::io::Result<()> {
        let bind_addr = format!("{}:{}", self.config.host, self.config.port);
        
        tracing::info!("Starting HTTP server at http://{}", bind_addr);

        HttpServer::new(move || {
            App::new()
                .app_data(state.clone())
                .configure(api::configure_routes)
                .route("/ws", web::get().to(websocket_handler))
                .route("/", web::get().to(index_handler))
                .route("/index.html", web::get().to(index_handler))
                .route("/static/{tail:.*}", web::get().to(static_handler))
        })
        .bind(&bind_addr)?
        .run()
        .await
    }
}

async fn index_handler() -> HttpResponse {
    let file_path = std::path::Path::new("frontend/dist/index.html");
    
    match tokio::fs::read(&file_path).await {
        Ok(content) => HttpResponse::Ok().content_type("text/html").body(content),
        Err(_) => HttpResponse::Ok()
            .content_type("text/html")
            .body(index_html()),
    }
}

async fn static_handler(req: HttpRequest) -> HttpResponse {
    let path = req.path().trim_start_matches("/static/");
    let file_path = std::path::Path::new("frontend/dist").join(path);
    
    let mime = if path.ends_with(".js") {
        "application/javascript"
    } else if path.ends_with(".css") {
        "text/css"
    } else if path.ends_with(".html") {
        "text/html"
    } else if path.ends_with(".png") {
        "image/png"
    } else if path.ends_with(".ico") {
        "image/x-icon"
    } else if path.ends_with(".svg") {
        "image/svg+xml"
    } else {
        "text/plain"
    };

    match tokio::fs::read(&file_path).await {
        Ok(content) => HttpResponse::Ok().content_type(mime).body(content),
        Err(_) => HttpResponse::NotFound().body("Not found"),
    }
}

const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(5);
const CLIENT_TIMEOUT: Duration = Duration::from_secs(30);

pub struct WsSession {
    id: uuid::Uuid,
    subscribed_variables: std::collections::HashSet<String>,
    hb: std::time::Instant,
    variable_store: Arc<crate::data::VariableStore>,
    alarm_engine: Arc<crate::alarms::AlarmEngine>,
}

impl WsSession {
    pub fn new(
        variable_store: Arc<crate::data::VariableStore>,
        alarm_engine: Arc<crate::alarms::AlarmEngine>,
    ) -> Self {
        Self {
            id: uuid::Uuid::new_v4(),
            subscribed_variables: std::collections::HashSet::new(),
            hb: std::time::Instant::now(),
            variable_store,
            alarm_engine,
        }
    }

    fn hb(&self, ctx: &mut ws::StreamHandshake<_, _>) {
        ctx.run_interval(HEARTBEAT_INTERVAL, |session, _| {
            if std::time::Instant::now().duration_since(session.hb) > CLIENT_TIMEOUT {
                tracing::warn!("WebSocket client heartbeat failed, disconnecting");
                session.stop();
                return;
            }
            session.ping(b"");
        });
    }
}

impl actix::Actor for WsSession {
    type Context = ws::WebsocketContext<Self>;

    fn started(&mut self, ctx: &mut Self::Context) {
        self.hb(ctx);
        tracing::info!("WebSocket session started: {}", self.id);
    }

    fn stopped(&mut self, _ctx: &mut Self::Context) {
        tracing::info!("WebSocket session stopped: {}", self.id);
    }
}

impl actix::StreamHandler<ws::Message, ws::Message> for WsSession {
    fn handle(&mut self, msg: ws::Message, ctx: &mut Self::Context) {
        match msg {
            ws::Message::Ping(msg) => {
                self.hb = std::time::Instant::now();
                ctx.pong(&msg);
            }
            ws::Message::Pong(_) => {
                self.hb = std::time::Instant::now();
            }
            ws::Message::Text(text) => {
                if let Ok(msg) = serde_json::from_str::<api::WsMessage>(&text) {
                    self.handle_message(msg, ctx);
                }
            }
            ws::Message::Binary(bin) => {
                tracing::warn!("Unexpected binary message");
            }
            ws::Message::Close(reason) => {
                ctx.close(reason);
                ctx.stop();
            }
            ws::Message::Continuation(_) => {
                ctx.stop();
            }
            ws::Message::Nop => {}
        }
    }
}

impl WsSession {
    fn handle_message(&mut self, msg: api::WsMessage, ctx: &mut ws::WebsocketContext<Self>) {
        match msg {
            api::WsMessage::Subscribe { variable_ids } => {
                for var_id in &variable_ids {
                    self.subscribed_variables.insert(var_id.clone());
                }
                let response = api::WsResponse::Subscribed { variable_ids };
                let _ = ctx.text(serde_json::to_string(&response).unwrap_or_default());
            }
            api::WsMessage::Unsubscribe { variable_ids } => {
                for var_id in &variable_ids {
                    self.subscribed_variables.remove(var_id);
                }
                let response = api::WsResponse::Unsubscribed { variable_ids };
                let _ = ctx.text(serde_json::to_string(&response).unwrap_or_default());
            }
            api::WsMessage::Write { variable_id, value } => {
                if let Ok(val) = serde_json::from_value::<crate::data::Value>(value) {
                    if let Some(update) = self.variable_store.update_value(
                        &variable_id,
                        val,
                        crate::data::Quality::Good,
                    ) {
                        let response = api::WsResponse::WriteResult {
                            variable_id: variable_id.clone(),
                            success: true,
                            error: None,
                        };
                        let _ = ctx.text(serde_json::to_string(&response).unwrap_or_default());

                        let response = api::WsResponse::VariableUpdate {
                            variable_id,
                            value: serde_json::to_value(&update.value).unwrap_or_default(),
                            quality: format!("{:?}", update.quality),
                            timestamp: update.timestamp.to_rfc3339(),
                        };
                        let _ = ctx.text(serde_json::to_string(&response).unwrap_or_default());
                    }
                }
            }
            api::WsMessage::Ping => {
                let response = api::WsResponse::Pong;
                let _ = ctx.text(serde_json::to_string(&response).unwrap_or_default());
            }
        }
    }
}

pub async fn websocket_handler(
    req: HttpRequest,
    stream: web::Payload,
    data: web::Data<AppState>,
) -> std::result::Result<HttpResponse, actix_web::Error> {
    let session = WsSession::new(
        data.variable_store.clone(),
        data.alarm_engine.clone(),
    );
    
    ws::start(session, &req, stream)
}

fn index_html() -> &'static str {
    r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>RustSCADA</title>
    <style>
        * { margin: 0; padding: 0; box-sizing: border-box; }
        body {
            font-family: 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif;
            background: linear-gradient(135deg, #1a1a2e 0%, #16213e 100%);
            color: #e0e0e0;
            min-height: 100vh;
            display: flex;
            flex-direction: column;
            align-items: center;
            justify-content: center;
        }
        .container {
            text-align: center;
            padding: 3rem;
            max-width: 800px;
        }
        h1 {
            font-size: 3rem;
            margin-bottom: 1rem;
            background: linear-gradient(90deg, #00d9ff, #00ff88);
            -webkit-background-clip: text;
            -webkit-text-fill-color: transparent;
            background-clip: text;
        }
        .subtitle {
            font-size: 1.2rem;
            color: #888;
            margin-bottom: 2rem;
        }
        .features {
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
            gap: 1.5rem;
            margin: 2rem 0;
        }
        .feature {
            background: rgba(255, 255, 255, 0.05);
            padding: 1.5rem;
            border-radius: 12px;
            border: 1px solid rgba(255, 255, 255, 0.1);
            transition: all 0.3s ease;
        }
        .feature:hover {
            transform: translateY(-5px);
            border-color: #00d9ff;
            box-shadow: 0 10px 30px rgba(0, 217, 255, 0.2);
        }
        .feature h3 {
            color: #00d9ff;
            margin-bottom: 0.5rem;
        }
        .status {
            margin-top: 2rem;
            padding: 1rem;
            background: rgba(0, 255, 136, 0.1);
            border-radius: 8px;
            border: 1px solid rgba(0, 255, 136, 0.3);
        }
        .status-dot {
            display: inline-block;
            width: 10px;
            height: 10px;
            background: #00ff88;
            border-radius: 50%;
            margin-right: 8px;
            animation: pulse 2s infinite;
        }
        @keyframes pulse {
            0%, 100% { opacity: 1; }
            50% { opacity: 0.5; }
        }
        .version {
            margin-top: 2rem;
            color: #666;
            font-size: 0.9rem;
        }
    </style>
</head>
<body>
    <div class="container">
        <h1>RustSCADA</h1>
        <p class="subtitle">High-Performance SCADA/HMI System</p>
        
        <div class="features">
            <div class="feature">
                <h3>Real-Time Data</h3>
                <p>WebSocket-based live monitoring</p>
            </div>
            <div class="feature">
                <h3>Alarm Management</h3>
                <p>Priority-based alarm handling</p>
            </div>
            <div class="feature">
                <h3>Trend Logging</h3>
                <p>Historical data & analytics</p>
            </div>
            <div class="feature">
                <h3>Secure Access</h3>
                <p>Role-based authentication</p>
            </div>
        </div>
        
        <div class="status">
            <span class="status-dot"></span>
            System Online
        </div>
        
        <p class="version">Version 0.1.0</p>
    </div>
</body>
</html>"#
}
