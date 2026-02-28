mod ws;

use axum::{routing::get, Router};
use tower_http::cors::CorsLayer;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/ws", get(ws::ws_handler))
        .route("/health", get(|| async { "ok" }))
        .route("/export/{order}/{format}", get(monad_server::export::export_handler))
        .layer(CorsLayer::permissive());

    let addr = "0.0.0.0:3001";
    println!("Monad server listening on {addr}");
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
