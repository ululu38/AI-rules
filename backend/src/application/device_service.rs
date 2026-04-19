// application/device_service.rs
//
// Use-cases:
//  - register_device
//  - request_token      (POST /device/request_token)
//  - search_device      (publish search_device command)
//  - push_message       (publish push_message command)
//  - get_device_tree    (recursive from DB)

use anyhow::Result;
use uuid::Uuid;
use serde_json::json;
use tracing::info;

use crate::domain::value_objects::{DeviceId, counter_to_topic};
use crate::domain::device::{Device, DeviceNode, MqttMessage, MqttHead};
use crate::infrastructure::{db::PgPool, mqtt::MqttClient, redis::RedisClient};
use crate::application::auth_service::{make_static_token, make_short_token, verify_static_token};

pub struct DeviceService {
    pub db:    PgPool,
    pub mqtt:  MqttClient,
    pub redis: RedisClient,
}

impl DeviceService {
    pub fn new(db: PgPool, mqtt: MqttClient, redis: RedisClient) -> Self {
        Self { db, mqtt, redis }
    }

    /// Register a new device for a user
    pub async fn register_device(
        &self,
        user_id: Uuid,
        device_id_hex: &str,
        name: Option<String>,
        parent_hex: Option<&str>,
    ) -> Result<Device> {
        let did = DeviceId::from_hex(device_id_hex)
            .map_err(|e| anyhow::anyhow!("{}", e))?;

        let static_token = make_static_token(&did.hex);

        let parent_id: Option<Uuid> = if let Some(p) = parent_hex {
            let row = sqlx::query!(
                "SELECT id FROM devices WHERE device_id_hex = $1", p
            ).fetch_optional(self.db.pool()).await?;
            row.map(|r| r.id)
        } else {
            None
        };

        let row = sqlx::query!(
            r#"
            INSERT INTO devices (device_id_hex, device_id_bin, type_id, user_id, name, parent_id, static_token)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING id, device_id_hex, device_id_bin, type_id, user_id, name,
                      parent_id, mqtt_topic, static_token, created_at, updated_at
            "#,
            did.hex,
            did.raw as i64,
            did.type_id as i16,
            user_id,
            name,
            parent_id,
            static_token,
        ).fetch_one(self.db.pool()).await?;

        Ok(Device {
            id:            row.id,
            device_id_hex: row.device_id_hex,
            device_id_bin: row.device_id_bin,
            type_id:       crate::domain::value_objects::DeviceType::from(row.type_id as u8),
            user_id:       row.user_id,
            name:          row.name,
            parent_id:     row.parent_id,
            mqtt_topic:    row.mqtt_topic,
            static_token:  row.static_token,
            created_at:    row.created_at,
            updated_at:    row.updated_at,
        })
    }

    /// Device calls this with its static token to get its dynamic MQTT topic
    pub async fn request_token(
        &self,
        device_id_hex: &str,
        static_token: &str,
    ) -> Result<String> {
        // Verify static token
        if !verify_static_token(device_id_hex, static_token) {
            anyhow::bail!("Invalid static token");
        }

        let row = sqlx::query!(
            "SELECT id, user_id, mqtt_topic FROM devices WHERE device_id_hex = $1",
            device_id_hex.to_uppercase()
        ).fetch_one(self.db.pool()).await?;

        // Allocate or reuse topic
        let topic = if let Some(t) = row.mqtt_topic {
            t
        } else {
            let ctr = sqlx::query_scalar!(
                "UPDATE topic_counter SET current = current + 1 WHERE id = 1 RETURNING current"
            ).fetch_one(self.db.pool()).await?;

            let topic = format!("/d/{}", counter_to_topic(ctr as u64));
            sqlx::query!(
                "UPDATE devices SET mqtt_topic = $1 WHERE id = $2",
                topic, row.id
            ).execute(self.db.pool()).await?;
            topic
        };

        // Store ACL/Session in Redis for fast lookup (e.g., by MQTT auth plugins)
        let redis_key = format!("device:auth:{}", device_id_hex.to_uppercase());
        let redis_val = json!({
            "topic": topic,
            "user_id": row.user_id
        }).to_string();
        self.redis.set_ex(&redis_key, &redis_val, 0).await?; // Store session mapping

        info!("Assigned dynamic topic for device {device_id_hex}: {topic}");
        Ok(topic)
    }

    /// Publish search_device command to a hub
    pub async fn search_device(
        &self,
        device_id_hex: &str,
        _token: &str,
        tree: Vec<DeviceNode>,
    ) -> Result<()> {
        let hex = device_id_hex.to_uppercase();
        let row = sqlx::query!("SELECT mqtt_topic FROM devices WHERE device_id_hex = $1", hex)
            .fetch_one(self.db.pool()).await?;
        
        let topic = row.mqtt_topic.unwrap_or_else(|| format!("/device/{}", hex));

        let msg = MqttMessage {
            method: "search_device".into(),
            head:   None,
            body:   serde_json::to_value(tree)?,
        };
        self.mqtt.publish(&topic, &serde_json::to_string(&msg)?).await?;
        Ok(())
    }

    /// Publish push_message command to a hub
    pub async fn push_message(
        &self,
        device_id_hex: &str,
        _token: &str,
        payload: serde_json::Value,
    ) -> Result<()> {
        let hex = device_id_hex.to_uppercase();
        let row = sqlx::query!("SELECT mqtt_topic FROM devices WHERE device_id_hex = $1", hex)
            .fetch_one(self.db.pool()).await?;
        
        let topic = row.mqtt_topic.unwrap_or_else(|| format!("/device/{}", hex));

        let msg = MqttMessage {
            method: "push_message".into(),
            head:   None,
            body:   json!([{"id": hex, "json": payload}]),
        };
        self.mqtt.publish(&topic, &serde_json::to_string(&msg)?).await?;
        Ok(())
    }

    /// Build device tree recursively from DB
    pub async fn get_device_tree(&self, user_id: Uuid) -> Result<Vec<DeviceNode>> {
        let all = sqlx::query!(
            "SELECT device_id_hex, parent_id, id FROM devices WHERE user_id = $1",
            user_id
        ).fetch_all(self.db.pool()).await?;

        // Build adjacency map
        use std::collections::HashMap;
        let mut children: HashMap<Uuid, Vec<(Uuid, String)>> = HashMap::new();
        let mut roots = vec![];

        for r in &all {
            if let Some(p) = r.parent_id {
                children.entry(p).or_default().push((r.id, r.device_id_hex.clone()));
            } else {
                roots.push((r.id, r.device_id_hex.clone()));
            }
        }

        fn build(
            id: Uuid,
            hex: &str,
            map: &HashMap<Uuid, Vec<(Uuid, String)>>,
        ) -> DeviceNode {
            let ch = map.get(&id).unwrap_or(&vec![]).iter()
                .map(|(cid, chex)| build(*cid, chex, map))
                .collect();
            DeviceNode { id: hex.to_string(), children: ch }
        }

        Ok(roots.iter().map(|(id, hex)| build(*id, hex, &children)).collect())
    }
}
