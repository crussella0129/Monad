use axum::body::Body;
use http_body_util::BodyExt;
use hyper::Request;
use monad_server::create_app;
use tower::ServiceExt;

#[tokio::test]
async fn export_stl_returns_binary() {
    let app = create_app();
    let req = Request::builder()
        .uri("/export/0/stl")
        .body(Body::empty())
        .unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), 200);

    let content_type = resp.headers().get("content-type").unwrap().to_str().unwrap();
    assert_eq!(content_type, "application/octet-stream");

    let body = resp.into_body().collect().await.unwrap().to_bytes();
    // Binary STL starts with 80-byte header then u32 triangle count
    assert!(body.len() > 84, "STL file too small: {} bytes", body.len());
}

#[tokio::test]
async fn export_obj_returns_text() {
    let app = create_app();
    let req = Request::builder()
        .uri("/export/0/obj")
        .body(Body::empty())
        .unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), 200);

    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let text = String::from_utf8_lossy(&body);
    assert!(text.contains("v "), "OBJ should contain vertex lines");
    assert!(text.contains("f "), "OBJ should contain face lines");
}

#[tokio::test]
async fn export_step_returns_valid() {
    let app = create_app();
    let req = Request::builder()
        .uri("/export/0/step")
        .body(Body::empty())
        .unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), 200);

    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let text = String::from_utf8_lossy(&body);
    assert!(text.contains("ISO-10303-21"), "STEP file should contain ISO header");
    assert!(
        text.contains("MANIFOLD_SOLID_BREP"),
        "STEP should contain MANIFOLD_SOLID_BREP entity"
    );
}

#[tokio::test]
async fn export_3mf_returns_binary() {
    let app = create_app();
    let req = Request::builder()
        .uri("/export/0/3mf")
        .body(Body::empty())
        .unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), 200);

    let body = resp.into_body().collect().await.unwrap().to_bytes();
    assert!(!body.is_empty(), "3MF file should not be empty");
}

#[tokio::test]
async fn export_invalid_format_returns_404() {
    let app = create_app();
    let req = Request::builder()
        .uri("/export/0/xyz")
        .body(Body::empty())
        .unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), 404);
}

#[tokio::test]
async fn health_endpoint_returns_ok() {
    let app = create_app();
    let req = Request::builder()
        .uri("/health")
        .body(Body::empty())
        .unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), 200);

    let body = resp.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(&body[..], b"ok");
}
