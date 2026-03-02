use axum::{
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    response::IntoResponse,
};
use serde::Deserialize;

use crate::eigenforms::generate_eigenform;
use crate::gallery;

#[derive(Deserialize)]
struct WsCommand {
    action: String,
    order: Option<u8>,
    id: Option<String>,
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
                            if socket
                                .send(Message::Text(resp.to_string().into()))
                                .await
                                .is_err()
                            {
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

                            let validation = result.shape.validate();
                            let face_count =
                                result.shape.store.solid_face_count(result.shape.solid);

                            let meta = serde_json::json!({
                                "name": result.name,
                                "order": result.order,
                                "vertices": result.mesh.vertices.len(),
                                "triangles": result.mesh.indices.len() / 3,
                                "topology": {
                                    "valid": validation.valid,
                                    "euler": validation.euler,
                                    "genus": validation.genus,
                                    "faces": face_count,
                                },
                            });
                            if socket
                                .send(Message::Text(meta.to_string().into()))
                                .await
                                .is_err()
                            {
                                break;
                            }
                        }
                        "gallery_list" => {
                            let entries = gallery::gallery_entries();
                            let resp = serde_json::json!(entries);
                            if socket
                                .send(Message::Text(resp.to_string().into()))
                                .await
                                .is_err()
                            {
                                break;
                            }
                        }
                        "gallery_mesh" => {
                            let id = cmd.id.unwrap_or_default();
                            let id_for_error = id.clone();
                            let result = tokio::task::spawn_blocking(move || {
                                gallery::generate_gallery_mesh(&id)
                            })
                            .await
                            .unwrap();

                            match result {
                                Some(gallery_result) => {
                                    let binary = gallery_result.mesh.to_binary();
                                    if socket
                                        .send(Message::Binary(binary.into()))
                                        .await
                                        .is_err()
                                    {
                                        break;
                                    }

                                    let validation = gallery_result.shape.validate();
                                    let face_count = gallery_result
                                        .shape
                                        .store
                                        .solid_face_count(gallery_result.shape.solid);

                                    let meta = serde_json::json!({
                                        "id": gallery_result.entry.id,
                                        "name": gallery_result.entry.name,
                                        "category": gallery_result.entry.category,
                                        "vertices": gallery_result.mesh.vertices.len(),
                                        "triangles": gallery_result.mesh.indices.len() / 3,
                                        "topology": {
                                            "valid": validation.valid,
                                            "euler": validation.euler,
                                            "genus": validation.genus,
                                            "faces": face_count,
                                        },
                                    });
                                    if socket
                                        .send(Message::Text(meta.to_string().into()))
                                        .await
                                        .is_err()
                                    {
                                        break;
                                    }
                                }
                                None => {
                                    let resp = serde_json::json!({
                                        "error": format!("Unknown gallery id: {}", id_for_error)
                                    });
                                    if socket
                                        .send(Message::Text(resp.to_string().into()))
                                        .await
                                        .is_err()
                                    {
                                        break;
                                    }
                                }
                            }
                        }
                        other => {
                            let resp = serde_json::json!({
                                "error": format!("Unknown action: {}", other)
                            });
                            if socket
                                .send(Message::Text(resp.to_string().into()))
                                .await
                                .is_err()
                            {
                                break;
                            }
                        }
                    },
                    Err(e) => {
                        let resp = serde_json::json!({
                            "error": format!("Invalid command: {}", e)
                        });
                        if socket
                            .send(Message::Text(resp.to_string().into()))
                            .await
                            .is_err()
                        {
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
