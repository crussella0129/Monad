use axum::{
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    response::IntoResponse,
};
use serde::Deserialize;
use crate::eigenforms::generate_eigenform;

#[derive(Deserialize)]
struct WsCommand {
    action: String,
    order: Option<u8>,
}

pub async fn ws_handler(ws: WebSocketUpgrade) -> impl IntoResponse {
    ws.on_upgrade(handle_socket)
}

async fn handle_socket(mut socket: WebSocket) {
    while let Some(Ok(msg)) = socket.recv().await {
        match msg {
            Message::Text(text) => {
                match serde_json::from_str::<WsCommand>(&text) {
                    Ok(cmd) => match cmd.action.as_str() {
                        "ping" => {
                            let resp = serde_json::json!({"status": "ok"});
                            if socket.send(Message::Text(resp.to_string().into())).await.is_err() {
                                break;
                            }
                        }
                        "eigenform" => {
                            let order = cmd.order.unwrap_or(0);
                            let result = tokio::task::spawn_blocking(move || {
                                generate_eigenform(order)
                            })
                            .await
                            .unwrap();

                            let binary = result.mesh.to_binary();
                            if socket.send(Message::Binary(binary.into())).await.is_err() {
                                break;
                            }

                            let meta = serde_json::json!({
                                "name": result.name,
                                "order": result.order,
                                "vertices": result.mesh.vertices.len(),
                                "triangles": result.mesh.indices.len() / 3,
                            });
                            if socket.send(Message::Text(meta.to_string().into())).await.is_err() {
                                break;
                            }
                        }
                        other => {
                            let resp = serde_json::json!({"error": format!("Unknown action: {}", other)});
                            if socket.send(Message::Text(resp.to_string().into())).await.is_err() {
                                break;
                            }
                        }
                    },
                    Err(e) => {
                        let resp = serde_json::json!({"error": format!("Invalid command: {}", e)});
                        if socket.send(Message::Text(resp.to_string().into())).await.is_err() {
                            break;
                        }
                    }
                }
            }
            Message::Close(_) => break,
            _ => {}
        }
    }
}
