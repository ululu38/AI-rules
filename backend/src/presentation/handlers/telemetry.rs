// presentation/handlers/telemetry.rs
use axum::{extract::{State, Path}, Json, http::{StatusCode, HeaderMap}};
use crate::presentation::state::AppState;

pub async fn get_telemetry(
    State(s): State<AppState>,
    Path(device_hex): Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let rows = sqlx::query!(
        r#"
        SELECT t.payload, t.received_at
        FROM telemetry t
        JOIN devices d ON d.id = t.device_id
        WHERE d.device_id_hex = $1
        ORDER BY t.received_at DESC
        LIMIT 100
        "#,
        device_hex.to_uppercase()
    ).fetch_all(s.db.pool()).await
     .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let data: Vec<_> = rows.iter().map(|r| serde_json::json!({
        "payload":     r.payload,
        "received_at": r.received_at,
    })).collect();

    Ok(Json(serde_json::json!({ "data": data })))
}
