// presentation/handlers/trigger.rs
use axum::{extract::State, Json, http::{StatusCode, HeaderMap}};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::presentation::state::AppState;
use crate::application::auth_service::verify_user_token;

fn extract_user(headers: &HeaderMap) -> Result<Uuid, (StatusCode, String)> {
    let bearer = headers
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or((StatusCode::UNAUTHORIZED, "Missing token".into()))?;
    let claims = verify_user_token(bearer)
        .map_err(|e| (StatusCode::UNAUTHORIZED, e.to_string()))?;
    Uuid::parse_str(&claims.sub)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}

#[derive(Deserialize)]
pub struct CreateTriggerReq {
    pub device_id: String,   // device_id_hex
    pub cron_expr: String,   // "0 6 * * *"
    pub action:    serde_json::Value,
}

pub async fn create_trigger(
    State(s): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<CreateTriggerReq>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let user_id = extract_user(&headers)?;

    let dev = sqlx::query!(
        "SELECT id FROM devices WHERE device_id_hex = $1 AND user_id = $2",
        body.device_id.to_uppercase(), user_id
    ).fetch_optional(s.db.pool()).await
     .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
     .ok_or((StatusCode::NOT_FOUND, "Device not found".into()))?;

    let row = sqlx::query!(
        "INSERT INTO triggers (user_id, device_id, cron_expr, action) VALUES ($1,$2,$3,$4) RETURNING id",
        user_id, dev.id, body.cron_expr, body.action
    ).fetch_one(s.db.pool()).await
     .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(serde_json::json!({ "id": row.id })))
}

pub async fn list_triggers(
    State(s): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let user_id = extract_user(&headers)?;

    let rows = sqlx::query!(
        "SELECT id, device_id, cron_expr, action, enabled, last_run FROM triggers WHERE user_id = $1",
        user_id
    ).fetch_all(s.db.pool()).await
     .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let list: Vec<_> = rows.iter().map(|r| serde_json::json!({
        "id":        r.id,
        "device_id": r.device_id,
        "cron":      r.cron_expr,
        "action":    r.action,
        "enabled":   r.enabled,
        "last_run":  r.last_run,
    })).collect();

    Ok(Json(serde_json::json!({ "triggers": list })))
}
