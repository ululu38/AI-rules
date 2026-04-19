// presentation/ws_handler.rs
//
// WebSocket endpoint at GET /ws
// Each connected client subscribes to the broadcast channel and receives
// real-time MQTT events as JSON text frames.

use axum::{
    extract::{State, WebSocketUpgrade},
    response::IntoResponse,
};
use axum::extract::ws::{WebSocket, Message};
use futures::{SinkExt, StreamExt};
use tracing::{info, error};

use crate::presentation::state::AppState;

pub async fn ws_route(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_ws(socket, state))
}

async fn handle_ws(socket: WebSocket, state: AppState) {
    let (mut sink, mut stream) = socket.split();
    let mut rx = state.ws_broadcaster.subscribe();

    info!("WebSocket client connected");

    // Task: forward broadcast → client
    let fwd = tokio::spawn(async move {
        loop {
            match rx.recv().await {
                Ok(msg) => {
                    if sink.send(Message::Text(msg)).await.is_err() {
                        break;
                    }
                }
                Err(tokio::sync::broadcast::error::RecvError::Lagged(n)) => {
                    error!("WS client lagged {n} messages");
                }
                Err(_) => break,
            }
        }
    });

    // Drain client messages (ping/pong handled by axum)
    while stream.next().await.is_some() {}

    fwd.abort();
    info!("WebSocket client disconnected");
}

// presentation/middleware.rs  (empty – placeholder for auth middleware)
