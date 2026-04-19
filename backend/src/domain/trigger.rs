// domain/trigger.rs
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trigger {
    pub id:        Uuid,
    pub user_id:   Uuid,
    pub device_id: Uuid,
    pub cron_expr: String,
    pub action:    serde_json::Value,
    pub enabled:   bool,
    pub last_run:  Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}
