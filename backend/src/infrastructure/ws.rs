// infrastructure/ws.rs
//
// Shared broadcast channel for WebSocket connections.
// MQTT messages get forwarded here so all frontend clients get real-time updates.

use tokio::sync::broadcast;
use serde_json::Value;

#[derive(Clone)]
pub struct WsBroadcaster(broadcast::Sender<String>);

impl WsBroadcaster {
    pub fn new() -> Self {
        let (tx, _) = broadcast::channel(256);
        Self(tx)
    }

    pub fn subscribe(&self) -> broadcast::Receiver<String> {
        self.0.subscribe()
    }

    pub fn send(&self, msg: String) {
        let _ = self.0.send(msg);
    }
}
