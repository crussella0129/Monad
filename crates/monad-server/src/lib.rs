pub mod eigenforms;
pub mod export;
mod ws;

use axum::{routing::get, Router};
use tower_http::cors::CorsLayer;

pub fn create_app() -> Router {
    Router::new()
        .route("/ws", get(ws::ws_handler))
        .route("/health", get(|| async { "ok" }))
        .route("/export/{order}/{format}", get(export::export_handler))
        .layer(CorsLayer::permissive())
}
