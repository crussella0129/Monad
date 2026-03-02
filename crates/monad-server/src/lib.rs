pub mod eigenforms;
pub mod export;
pub mod gallery;
mod ws;

use axum::{routing::get, Json, Router};
use tower_http::cors::CorsLayer;

pub fn create_app() -> Router {
    Router::new()
        .route("/ws", get(ws::ws_handler))
        .route("/health", get(|| async { "ok" }))
        .route("/export/{order}/{format}", get(export::export_handler))
        .route(
            "/export/gallery/{id}/{format}",
            get(export::gallery_export_handler),
        )
        .route("/gallery", get(gallery_list_handler))
        .layer(CorsLayer::permissive())
}

async fn gallery_list_handler() -> Json<Vec<gallery::GalleryEntry>> {
    Json(gallery::gallery_entries())
}
