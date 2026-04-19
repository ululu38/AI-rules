// presentation/handlers/device.rs
use axum::{extract::{State, Path}, Json, http::{StatusCode, HeaderMap}};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::presentation::state::AppState;
use crate::application::auth_service::verify_user_token;
use crate::domain::device::DeviceNode;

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

// ── POST /device/request_token ────────────────────────────────
#[derive(Deserialize)]
pub struct RequestTokenReq {
    pub device_id: String,
    pub token:     String,
}

#[derive(Serialize)]
pub struct RequestTokenResp {
    pub topic: String,
}

pub async fn request_token(
    State(s): State<AppState>,
    Json(body): Json<RequestTokenReq>,
) -> Result<Json<RequestTokenResp>, (StatusCode, String)> {
    let topic = s.device_svc.request_token(&body.device_id, &body.token)
        .await
        .map_err(|e| (StatusCode::UNAUTHORIZED, e.to_string()))?;
    Ok(Json(RequestTokenResp { topic }))
}

// ── POST /device/register ─────────────────────────────────────
#[derive(Deserialize)]
pub struct RegisterDeviceReq {
    pub device_id: String,
    pub name:      Option<String>,
    pub parent_id: Option<String>,
}

pub async fn register(
    State(s): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<RegisterDeviceReq>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let user_id = extract_user(&headers)?;
    let dev = s.device_svc.register_device(
        user_id,
        &body.device_id,
        body.name,
        body.parent_id.as_deref(),
    ).await.map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;

    Ok(Json(serde_json::json!({
        "id": dev.id,
        "device_id": dev.device_id_hex,
        "type": format!("{:?}", dev.type_id),
        "static_token": dev.static_token,
    })))
}

// ── POST /device/search ───────────────────────────────────────
#[derive(Deserialize)]
pub struct SearchReq {
    pub device_id: String,
    pub token:     String,
}

pub async fn search_device(
    State(s): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<SearchReq>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let user_id = extract_user(&headers)?;
    let tree = s.device_svc.get_device_tree(user_id)
        .await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    s.device_svc.search_device(&body.device_id, &body.token, tree.clone())
        .await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(serde_json::json!({ "tree": tree })))
}

// ── POST /device/push ─────────────────────────────────────────
#[derive(Deserialize)]
pub struct PushReq {
    pub device_id: String,
    pub token:     String,
    pub payload:   serde_json::Value,
}

pub async fn push_message(
    State(s): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<PushReq>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let _ = extract_user(&headers)?;
    s.device_svc.push_message(&body.device_id, &body.token, body.payload)
        .await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(serde_json::json!({ "ok": true })))
}

// ── GET /device/tree ──────────────────────────────────────────
pub async fn device_tree(
    State(s): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let user_id = extract_user(&headers)?;
    let tree = s.device_svc.get_device_tree(user_id)
        .await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(serde_json::json!({ "tree": tree })))
}
