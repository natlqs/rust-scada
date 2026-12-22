use actix_web::{web, HttpRequest, HttpResponse, Result as ActixResult};
use serde::{Deserialize, Serialize};
use crate::AppState;

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub token: String,
    pub user_id: String,
    pub username: String,
    pub role: String,
}

#[derive(Debug, Serialize)]
pub struct ApiResponse<T: Serialize> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    pub fn error(message: String) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(message),
        }
    }
}

pub async fn health_check() -> ActixResult<HttpResponse> {
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "status": "healthy",
        "version": env!("CARGO_PKG_VERSION")
    })))
}

pub async fn login(
    data: web::Data<AppState>,
    body: web::Json<LoginRequest>,
) -> ActixResult<HttpResponse> {
    match data.auth.login(&body.username, &body.password) {
        Ok(token) => Ok(HttpResponse::Ok().json(LoginResponse {
            token: token.token,
            user_id: token.user_id,
            username: token.username,
            role: format!("{:?}", token.role),
        })),
        Err(e) => Ok(HttpResponse::Unauthorized().json(ApiResponse::<()>::error(e.to_string()))),
    }
}

pub async fn logout(
    data: web::Data<AppState>,
    req: HttpRequest,
) -> ActixResult<HttpResponse> {
    if let Some(auth_header) = req.headers().get("Authorization") {
        if let Ok(token) = auth_header.to_str() {
            let _ = data.auth.logout(token);
        }
    }
    Ok(HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({}))))
}

pub async fn get_variables(data: web::Data<AppState>) -> ActixResult<HttpResponse> {
    let variables = data.variable_store.get_all();
    Ok(HttpResponse::Ok().json(ApiResponse::success(variables)))
}

#[derive(Debug, Deserialize)]
pub struct WriteValueRequest {
    pub value: serde_json::Value,
}

pub async fn write_variable(
    data: web::Data<AppState>,
    path: web::Path<String>,
    body: web::Json<WriteValueRequest>,
) -> ActixResult<HttpResponse> {
    let var_id = path.into_inner();

    let value = match serde_json::from_value::<crate::data::Value>(body.value.clone()) {
        Ok(v) => v,
        Err(_) => {
            return Ok(HttpResponse::BadRequest().json(ApiResponse::<()>::error(
                "Invalid value format".to_string(),
            )))
        }
    };

    match data.variable_store.update_value(&var_id, value, crate::data::Quality::Good) {
        Some(_) => Ok(HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({
            "message": "Value written successfully"
        })))),
        None => Ok(HttpResponse::NotFound().json(ApiResponse::<()>::error(
            "Variable not found".to_string(),
        ))),
    }
}

pub async fn get_alarms(data: web::Data<AppState>) -> ActixResult<HttpResponse> {
    let alarms = data.alarm_engine.get_all_definitions();
    Ok(HttpResponse::Ok().json(ApiResponse::success(alarms)))
}

pub async fn get_active_alarms(data: web::Data<AppState>) -> ActixResult<HttpResponse> {
    let alarms = data.alarm_engine.get_active_alarms();
    Ok(HttpResponse::Ok().json(ApiResponse::success(alarms)))
}

#[derive(Debug, Deserialize)]
pub struct AckAlarmRequest {
    pub user_id: String,
}

pub async fn acknowledge_alarm(
    data: web::Data<AppState>,
    path: web::Path<String>,
    body: web::Json<AckAlarmRequest>,
) -> ActixResult<HttpResponse> {
    let alarm_id = path.into_inner();

    match data.alarm_engine.acknowledge(&alarm_id, &body.user_id) {
        Some(_) => Ok(HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({
            "message": "Alarm acknowledged"
        })))),
        None => Ok(HttpResponse::NotFound().json(ApiResponse::<()>::error(
            "Alarm not found or already inactive".to_string(),
        ))),
    }
}

pub async fn get_trends(data: web::Data<AppState>) -> ActixResult<HttpResponse> {
    let trends = data.trend_logger.get_all_archives();
    Ok(HttpResponse::Ok().json(ApiResponse::success(trends)))
}

#[derive(Debug, Deserialize)]
pub struct TrendDataQuery {
    pub start_time: Option<String>,
    pub end_time: Option<String>,
    pub max_samples: Option<usize>,
}

pub async fn get_trend_data(
    data: web::Data<AppState>,
    path: web::Path<String>,
    query: web::Query<TrendDataQuery>,
) -> ActixResult<HttpResponse> {
    let archive_id = path.into_inner();

    let start = query.start_time.as_ref().and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok()).map(|dt| dt.with_timezone(&chrono::Utc));
    let end = query.end_time.as_ref().and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok()).map(|dt| dt.with_timezone(&chrono::Utc));

    let samples = data.trend_logger.query(&archive_id, start, end, query.max_samples);
    Ok(HttpResponse::Ok().json(ApiResponse::success(samples)))
}

#[derive(Debug, Deserialize)]
pub struct ExportQuery {
    pub format: Option<String>,
}

pub async fn export_trend(
    data: web::Data<AppState>,
    path: web::Path<String>,
    _query: web::Query<ExportQuery>,
) -> ActixResult<HttpResponse> {
    let archive_id = path.into_inner();

    match data.trend_logger.export_csv(&archive_id) {
        Some(csv) => Ok(HttpResponse::Ok()
            .content_type("text/csv")
            .body(csv)),
        None => Ok(HttpResponse::NotFound().json(ApiResponse::<()>::error(
            "Archive not found or empty".to_string(),
        ))),
    }
}

pub fn configure_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api")
            .route("/health", web::get().to(health_check))
            .route("/auth/login", web::post().to(login))
            .route("/auth/logout", web::post().to(logout))
            .route("/variables", web::get().to(get_variables))
            .route("/variables/{id}/value", web::put().to(write_variable))
            .route("/alarms", web::get().to(get_alarms))
            .route("/alarms/active", web::get().to(get_active_alarms))
            .route("/alarms/{id}/ack", web::post().to(acknowledge_alarm))
            .route("/trends", web::get().to(get_trends))
            .route("/trends/{id}/data", web::get().to(get_trend_data))
            .route("/trends/{id}/export", web::get().to(export_trend))
    );
}
