// infrastructure/mqtt.rs
//
// MQTT client based on rumqttc.
// - Connects to broker on startup
// - Subscribes to /server  (device telemetry)
// - Receives commands and forwards to WsBroadcaster
// - Provides publish() for sending commands to devices

use anyhow::Result;
use rumqttc::{AsyncClient, EventLoop, MqttOptions, QoS, Event, Packet};
use tokio::sync::Mutex;
use std::sync::Arc;
use tracing::{info, error, warn};
use serde_json;

use crate::infrastructure::{ws::WsBroadcaster, db::PgPool, redis::RedisClient};

#[derive(Clone)]
pub struct MqttClient {
    client: AsyncClient,
}

impl MqttClient {
    pub async fn connect(
        host:     &str,
        port:     u16,
        user:     &str,
        pass:     &str,
        ws_tx:    WsBroadcaster,
        db:       PgPool,
        _redis:   RedisClient,
    ) -> Result<Self> {
        let mut opts = MqttOptions::new("iot-backend", host, port);
        opts.set_credentials(user, pass);
        opts.set_keep_alive(std::time::Duration::from_secs(30));
        opts.set_clean_session(true);

        let (client, mut eventloop) = AsyncClient::new(opts, 128);

        // Subscribe to /server (device → server)
        client.subscribe("/server", QoS::AtLeastOnce).await?;
        info!("MQTT connected to {host}:{port}, subscribed to /server");

        // Spawn event loop task
        let ws_fwd = ws_tx.clone();
        let db_clone = db.clone();
        tokio::spawn(async move {
            loop {
                match eventloop.poll().await {
                    Ok(Event::Incoming(Packet::Publish(p))) => {
                        let topic   = p.topic.clone();
                        let payload = String::from_utf8_lossy(&p.payload).to_string();
                        info!("MQTT ← [{topic}] {payload}");

                        // Forward to WebSocket clients
                        ws_fwd.send(serde_json::json!({
                            "event": "mqtt_message",
                            "topic": topic,
                            "payload": payload
                        }).to_string());

                        // Store telemetry to DB
                        if topic == "/server" {
                            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&payload) {
                                let method = v["method"].as_str().unwrap_or("").to_string();
                                if method == "telemetry" {
                                    // Persist to telemetry table
                                    let device_hex = v["head"]["device_id"]
                                        .as_str().unwrap_or("").to_uppercase();
                                    if !device_hex.is_empty() {
                                        let _ = sqlx::query!(
                                            r#"
                                            INSERT INTO telemetry (device_id, payload)
                                            SELECT id, $2 FROM devices WHERE device_id_hex = $1
                                            "#,
                                            device_hex,
                                            serde_json::to_value(&v["body"]).unwrap_or(serde_json::Value::Null)
                                        ).execute(db_clone.pool()).await;
                                    }
                                }
                            }
                        }
                    }
                    Ok(Event::Incoming(Packet::ConnAck(_))) => {
                        info!("MQTT broker acknowledged connection");
                    }
                    Err(e) => {
                        error!("MQTT error: {e}");
                        tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
                    }
                    _ => {}
                }
            }
        });

        Ok(Self { client })
    }

    pub async fn publish(&self, topic: &str, payload: &str) -> Result<()> {
        self.client.publish(topic, QoS::AtLeastOnce, false, payload.as_bytes()).await?;
        info!("MQTT → [{topic}] {payload}");
        Ok(())
    }
}
