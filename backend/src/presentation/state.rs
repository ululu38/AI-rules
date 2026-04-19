// presentation/state.rs
use std::sync::Arc;
use crate::infrastructure::{db::PgPool, mqtt::MqttClient, redis::RedisClient, ws::WsBroadcaster};
use crate::application::device_service::DeviceService;

#[derive(Clone)]
pub struct AppState {
    pub db:             PgPool,
    pub mqtt:           MqttClient,
    pub redis:          RedisClient,
    pub ws_broadcaster: WsBroadcaster,
    pub device_svc:     Arc<DeviceService>,
}

impl AppState {
    pub fn new(db: PgPool, redis: RedisClient, mqtt: MqttClient, ws_tx: WsBroadcaster) -> Self {
        let device_svc = Arc::new(DeviceService::new(db.clone(), mqtt.clone(), redis.clone()));
        Self { db, mqtt, redis, ws_broadcaster: ws_tx, device_svc }
    }
}
