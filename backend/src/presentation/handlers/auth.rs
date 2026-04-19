// presentation/handlers/auth.rs
use axum::{extract::State, Json, http::StatusCode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use bcrypt::{hash, verify, DEFAULT_COST};

use crate::presentation::state::AppState;
use crate::application::auth_service::make_user_token;

#[derive(Deserialize)]
pub struct RegisterReq {
    pub username: String,
    pub email:    String,
    pub password: String,
}

#[derive(Serialize)]
pub struct AuthResp {
    pub token: String,
    pub user_id: String,
}

pub async fn register(
    State(s): State<AppState>,
    Json(body): Json<RegisterReq>,
) -> Result<Json<AuthResp>, (StatusCode, String)> {
    let hashed = hash(&body.password, DEFAULT_COST)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let row = sqlx::query!(
        "INSERT INTO users (username, email, password) VALUES ($1,$2,$3) RETURNING id",
        body.username, body.email, hashed
    ).fetch_one(s.db.pool()).await
     .map_err(|e| (StatusCode::CONFLICT, e.to_string()))?;

    let token = make_user_token(row.id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(AuthResp { token, user_id: row.id.to_string() }))
}

#[derive(Deserialize)]
pub struct LoginReq {
    pub email:    String,
    pub password: String,
}

pub async fn login(
    State(s): State<AppState>,
    Json(body): Json<LoginReq>,
) -> Result<Json<AuthResp>, (StatusCode, String)> {
    let row = sqlx::query!(
        "SELECT id, password FROM users WHERE email = $1", body.email
    ).fetch_optional(s.db.pool()).await
     .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
     .ok_or((StatusCode::UNAUTHORIZED, "Invalid credentials".into()))?;

    if !verify(&body.password, &row.password)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))? {
        return Err((StatusCode::UNAUTHORIZED, "Invalid credentials".into()));
    }

    let token = make_user_token(row.id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(AuthResp { token, user_id: row.id.to_string() }))
}
