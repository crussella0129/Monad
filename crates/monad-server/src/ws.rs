use axum::{
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    response::IntoResponse,
};
use serde::Deserialize;
use monad_server::eigenforms::generate_eigenform;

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
                if let Ok(cmd) = serde_json::from_str::<WsCommand>(&text) {
                    match cmd.action.as_str() {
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
                        _ => {}
                    }
                }
            }
            Message::Close(_) => break,
            _ => {}
        }
    }
}
