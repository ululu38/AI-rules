// domain/device.rs
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use super::value_objects::{DeviceId, DeviceType};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Device {
    pub id:            Uuid,
    pub device_id_hex: String,
    pub device_id_bin: i64,
    pub type_id:       DeviceType,
    pub user_id:       Uuid,
    pub name:          Option<String>,
    pub parent_id:     Option<Uuid>,
    pub mqtt_topic:    Option<String>,
    pub static_token:  String,
    pub created_at:    DateTime<Utc>,
    pub updated_at:    DateTime<Utc>,
}

/// Tree representation for search_device response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceNode {
    pub id:       String,
    pub children: Vec<DeviceNode>,
}

/// MQTT message wrapper
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MqttMessage {
    pub method: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head:   Option<MqttHead>,
    pub body:   serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MqttHead {
    pub token: String,
}
