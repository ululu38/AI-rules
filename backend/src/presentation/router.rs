// presentation/router.rs
use axum::{
    Router,
    routing::{get, post},
};
use tower_http::cors::{CorsLayer, Any};
use tower_http::trace::TraceLayer;

use crate::infrastructure::{db::PgPool, mqtt::MqttClient, redis::RedisClient, ws::WsBroadcaster};
use super::state::AppState;
use super::handlers::{device, auth, trigger, telemetry};
use super::ws_handler::ws_route;

pub fn build_router(
    db:    PgPool,
    redis: RedisClient,
    mqtt:  MqttClient,
    ws_tx: WsBroadcaster,
) -> Router {
    let state = AppState::new(db, redis, mqtt, ws_tx);

    let api = Router::new()
        // ── Auth ────────────────────────────────────────────────
        .route("/auth/register",  post(auth::register))
        .route("/auth/login",     post(auth::login))
        // ── Device ──────────────────────────────────────────────
        .route("/device/request_token",  post(device::request_token))
        .route("/device/register",       post(device::register))
        .route("/device/search",         post(device::search_device))
        .route("/device/push",           post(device::push_message))
        .route("/device/tree",           get(device::device_tree))
        // ── Triggers ────────────────────────────────────────────
        .route("/trigger",               post(trigger::create_trigger))
        .route("/trigger",               get(trigger::list_triggers))
        // ── Telemetry ───────────────────────────────────────────
        .route("/telemetry/:device_hex", get(telemetry::get_telemetry));

    Router::new()
        .nest("/api", api)
        .route("/ws",    get(ws_route))
        .route("/health", get(|| async { "ok" }))
        .layer(CorsLayer::new().allow_origin(Any).allow_headers(Any).allow_methods(Any))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
