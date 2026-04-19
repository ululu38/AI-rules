// application/scheduler.rs
//
// Polls the `triggers` table every minute and fires due cron jobs.
// Uses `cron` crate to evaluate expressions.

use anyhow::Result;
use chrono::Utc;
use tracing::{info, error};
use cron::Schedule;
use std::str::FromStr;

use crate::infrastructure::{db::PgPool, mqtt::MqttClient};
use crate::domain::device::MqttMessage;

pub struct TriggerScheduler {
    db:   PgPool,
    mqtt: MqttClient,
}

impl TriggerScheduler {
    pub fn new(db: PgPool, mqtt: MqttClient) -> Self {
        Self { db, mqtt }
    }

    pub async fn run(&self) {
        info!("Trigger scheduler started");
        loop {
            if let Err(e) = self.tick().await {
                error!("Scheduler error: {e}");
            }
            tokio::time::sleep(tokio::time::Duration::from_secs(30)).await;
        }
    }

    async fn tick(&self) -> Result<()> {
        let now = Utc::now();
        let triggers = sqlx::query!(
            r#"
            SELECT t.id, t.cron_expr, t.action, t.last_run,
                   d.device_id_hex, d.mqtt_topic
            FROM triggers t
            JOIN devices d ON d.id = t.device_id
            WHERE t.enabled = true
            "#
        ).fetch_all(self.db.pool()).await?;

        for row in triggers {
            // ... (keep the schedule logic)
            let schedule = match Schedule::from_str(&row.cron_expr) {
                Ok(s) => s,
                Err(e) => { error!("Bad cron {}: {e}", row.cron_expr); continue; }
            };

            let after = row.last_run.unwrap_or(chrono::DateTime::<Utc>::MIN_UTC);
            if let Some(next) = schedule.after(&after).next() {
                if next <= now {
                    info!("Firing trigger {} for device {}", row.id, row.device_id_hex);
                    
                    let topic = row.mqtt_topic.clone().unwrap_or_else(|| format!("/device/{}", row.device_id_hex));
                    
                    let msg = MqttMessage {
                        method: "push_message".into(),
                        head:   None,
                        body:   row.action.clone(),
                    };
                    self.mqtt.publish(&topic, &serde_json::to_string(&msg)?).await?;

                    sqlx::query!(
                        "UPDATE triggers SET last_run = $1 WHERE id = $2",
                        now, row.id
                    ).execute(self.db.pool()).await?;
                }
            }
        }
        Ok(())
    }
}
