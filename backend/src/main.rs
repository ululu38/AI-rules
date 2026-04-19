// src/main.rs  –  entrypoint
mod domain;
mod application;
mod infrastructure;
mod presentation;

use std::sync::Arc;
use anyhow::Result;
use tracing::info;
use tracing_subscriber::{EnvFilter, fmt};

use infrastructure::{
    db::PgPool,
    mqtt::MqttClient,
    redis::RedisClient,
    ws::WsBroadcaster,
};
use presentation::router::build_router;
use application::scheduler::TriggerScheduler;

#[tokio::main]
async fn main() -> Result<()> {
    fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    info!("Starting IoT Backend...");

    // ── Infrastructure setup ───────────────────────────────────
    let db      = PgPool::connect(&std::env::var("DATABASE_URL")?).await?;
    let redis   = RedisClient::connect(&std::env::var("REDIS_URL")?).await?;
    let ws_tx   = WsBroadcaster::new();
    let mqtt    = MqttClient::connect(
        &std::env::var("MQTT_HOST").unwrap_or("localhost".into()),
        std::env::var("MQTT_PORT").unwrap_or("1883".into()).parse()?,
        &std::env::var("MQTT_USER").unwrap_or("backend".into()),
        &std::env::var("MQTT_PASS").unwrap_or("backend_pass".into()),
        ws_tx.clone(),
        db.clone(),
        redis.clone(),
    ).await?;

    // ── Scheduler for time triggers ────────────────────────────
    let scheduler = TriggerScheduler::new(db.clone(), mqtt.clone());
    tokio::spawn(async move { scheduler.run().await });

    // ── HTTP server ─────────────────────────────────────────────
    let app = build_router(db, redis, mqtt, ws_tx);
    let addr = "0.0.0.0:8080";
    info!("Listening on {addr}");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
