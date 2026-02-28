# Phase 1 Completion — Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Complete Monad's Phase 1 vertical slice with file export (STL/OBJ/STEP), integration tests, and a polished Three.js viewport with proper OrbitControls.

**Architecture:** Single `monad-server` crate depending on Crusst via git. Add `lib.rs` for test access, `export.rs` for REST download endpoints. Frontend gets OrbitControls and export UI. Three vertical slices delivered end-to-end.

**Tech Stack:** Rust 1.93, Crusst (git dep), Axum 0.8, tokio, Three.js 0.183, React 19, Vite 7

**Prerequisites:**
- Rust toolchain installed (`rustup`)
- Node.js 20+ and npm
- Crusst builds: `cd /c/Users/charl/Crusst && cargo test`
- Monad builds: `cd /c/Users/charl/Monad && cargo build`

---

## Task 1: Add `lib.rs` for Test Access

**Files:**
- Create: `crates/monad-server/src/lib.rs`
- Modify: `crates/monad-server/src/main.rs` (add `use monad_server::...` imports)

**Step 1: Create lib.rs that re-exports public modules**

```rust
// crates/monad-server/src/lib.rs
pub mod eigenforms;
```

**Step 2: Update main.rs to import from lib**

Change `main.rs` to use `mod ws;` (ws stays private — it has the Axum handler) and import eigenforms from the library:

```rust
// crates/monad-server/src/main.rs
mod ws;

use axum::{routing::get, Router};
use tower_http::cors::CorsLayer;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/ws", get(ws::ws_handler))
        .route("/health", get(|| async { "ok" }))
        .layer(CorsLayer::permissive());

    let addr = "0.0.0.0:3001";
    println!("Monad server listening on {addr}");
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
```

**Step 3: Update ws.rs import**

Change `use crate::eigenforms::generate_eigenform;` to `use monad_server::eigenforms::generate_eigenform;`.

**Step 4: Verify it builds**

Run: `cd /c/Users/charl/Monad && cargo build`
Expected: Compiles with no errors.

**Step 5: Commit**

```bash
git add crates/monad-server/src/lib.rs crates/monad-server/src/main.rs crates/monad-server/src/ws.rs
git commit -m "refactor: add lib.rs for integration test access"
```

---

## Task 2: Write Eigenform Generation Tests

**Files:**
- Create: `crates/monad-server/tests/eigenforms_test.rs`

**Step 1: Write tests that exercise Crusst through monad-server**

```rust
// crates/monad-server/tests/eigenforms_test.rs
use monad_server::eigenforms::generate_eigenform;

#[test]
fn eigenform_order0_sphere_produces_mesh() {
    let result = generate_eigenform(0);
    assert_eq!(result.order, 0);
    assert!(result.name.contains("Sphere"));
    let tri_count = result.mesh.indices.len() / 3;
    assert!(tri_count > 100, "Sphere should have >100 triangles, got {tri_count}");
}

#[test]
fn eigenform_order1_cone_produces_mesh() {
    let result = generate_eigenform(1);
    assert_eq!(result.order, 1);
    assert!(result.name.contains("Cone"));
    let tri_count = result.mesh.indices.len() / 3;
    assert!(tri_count > 100, "Cone should have >100 triangles, got {tri_count}");
}

#[test]
fn eigenform_order2_helix_produces_mesh() {
    let result = generate_eigenform(2);
    assert_eq!(result.order, 2);
    assert!(result.name.contains("Helix"));
    let tri_count = result.mesh.indices.len() / 3;
    assert!(tri_count > 200, "Helix should have >200 triangles, got {tri_count}");
}

#[test]
fn eigenform_order3_horn_produces_mesh() {
    let result = generate_eigenform(3);
    assert_eq!(result.order, 3);
    assert!(result.name.contains("Horn"));
    let tri_count = result.mesh.indices.len() / 3;
    assert!(tri_count > 200, "Horn should have >200 triangles, got {tri_count}");
}

#[test]
fn eigenform_unknown_order_falls_back() {
    let result = generate_eigenform(99);
    // Should not panic, returns a fallback mesh
    assert!(result.mesh.vertices.len() > 0);
}
```

**Step 2: Run tests to verify they pass**

Run: `cd /c/Users/charl/Monad && cargo test -p monad-server --test eigenforms_test -- --test-threads=1`
Expected: All 5 tests PASS.

Note: `--test-threads=1` because each eigenform computes a large mesh and we don't want to exhaust memory running them in parallel.

**Step 3: Commit**

```bash
git add crates/monad-server/tests/eigenforms_test.rs
git commit -m "test: add eigenform generation tests — all 4 orders produce valid meshes"
```

---

## Task 3: Add Export REST Endpoints

**Files:**
- Create: `crates/monad-server/src/export.rs`
- Modify: `crates/monad-server/src/lib.rs` (add `pub mod export;`)
- Modify: `crates/monad-server/src/main.rs` (add export routes)
- Modify: `crates/monad-server/Cargo.toml` (add `tempfile` dependency)

**Step 1: Add tempfile dependency**

```toml
# Add to [dependencies] in crates/monad-server/Cargo.toml
tempfile = "3"
```

**Step 2: Write export.rs with REST handlers**

```rust
// crates/monad-server/src/export.rs
use axum::{
    extract::Path,
    http::{header, StatusCode},
    response::{IntoResponse, Response},
};
use crate::eigenforms::generate_eigenform;

pub async fn export_handler(Path((order, format)): Path<(u8, String)>) -> Response {
    let format = format.to_lowercase();
    let (content_type, extension) = match format.as_str() {
        "stl" => ("application/octet-stream", "stl"),
        "obj" => ("text/plain", "obj"),
        "step" | "stp" => ("application/step", "step"),
        _ => {
            return (StatusCode::NOT_FOUND, "Unsupported format. Use: stl, obj, step").into_response();
        }
    };

    let result = tokio::task::spawn_blocking(move || {
        let eigenform = generate_eigenform(order);
        let tmp_dir = tempfile::tempdir().map_err(|e| e.to_string())?;
        let file_path = tmp_dir.path().join(format!("eigenform.{extension}"));

        match format.as_str() {
            "stl" => crusst::export::write_stl(&eigenform.mesh, &file_path)
                .map_err(|e| e.to_string())?,
            "obj" => crusst::obj_export::write_obj(&eigenform.mesh, &file_path)
                .map_err(|e| e.to_string())?,
            "step" | "stp" => crusst::step_export::write_step(&eigenform.mesh, &file_path)
                .map_err(|e| e.to_string())?,
            _ => unreachable!(),
        }

        let bytes = std::fs::read(&file_path).map_err(|e| e.to_string())?;
        Ok::<(Vec<u8>, String), String>((bytes, eigenform.name))
    })
    .await;

    match result {
        Ok(Ok((bytes, name))) => {
            let filename = format!("{}.{}", name.replace(' ', "_").replace(['(', ')', '[', ']'], ""), extension);
            (
                StatusCode::OK,
                [
                    (header::CONTENT_TYPE, content_type.to_string()),
                    (header::CONTENT_DISPOSITION, format!("attachment; filename=\"{filename}\"")),
                ],
                bytes,
            ).into_response()
        }
        Ok(Err(e)) => (StatusCode::INTERNAL_SERVER_ERROR, format!("Export failed: {e}")).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, format!("Task failed: {e}")).into_response(),
    }
}
```

**Step 3: Register the module in lib.rs**

```rust
// crates/monad-server/src/lib.rs
pub mod eigenforms;
pub mod export;
```

**Step 4: Add export route to main.rs**

Add this route to the Router in `main.rs`:

```rust
.route("/export/{order}/{format}", get(monad_server::export::export_handler))
```

The full router becomes:

```rust
let app = Router::new()
    .route("/ws", get(ws::ws_handler))
    .route("/health", get(|| async { "ok" }))
    .route("/export/{order}/{format}", get(monad_server::export::export_handler))
    .layer(CorsLayer::permissive());
```

**Step 5: Verify it builds**

Run: `cd /c/Users/charl/Monad && cargo build`
Expected: Compiles with no errors.

**Step 6: Commit**

```bash
git add crates/monad-server/src/export.rs crates/monad-server/src/lib.rs crates/monad-server/src/main.rs crates/monad-server/Cargo.toml
git commit -m "feat: add REST export endpoints for STL, OBJ, and STEP download"
```

---

## Task 4: Write Export Endpoint Tests

**Files:**
- Create: `crates/monad-server/tests/export_test.rs`
- Modify: `crates/monad-server/src/lib.rs` (expose app builder for testing)
- Modify: `crates/monad-server/src/main.rs` (extract app builder)
- Modify: `crates/monad-server/Cargo.toml` (add test deps)

**Step 1: Extract app builder into lib.rs for testability**

Add a `create_app()` function so tests can construct the Axum app:

```rust
// crates/monad-server/src/lib.rs
pub mod eigenforms;
pub mod export;

use axum::{routing::get, Router};
use tower_http::cors::CorsLayer;

pub fn create_app() -> Router {
    Router::new()
        .route("/ws", get(ws::ws_handler))
        .route("/health", get(|| async { "ok" }))
        .route("/export/{order}/{format}", get(export::export_handler))
        .layer(CorsLayer::permissive())
}

mod ws;
```

Update `main.rs` to use it:

```rust
// crates/monad-server/src/main.rs
use monad_server::create_app;

#[tokio::main]
async fn main() {
    let app = create_app();
    let addr = "0.0.0.0:3001";
    println!("Monad server listening on {addr}");
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
```

**Step 2: Add test dependencies to Cargo.toml**

```toml
# Add to crates/monad-server/Cargo.toml
[dev-dependencies]
tower = { version = "0.5", features = ["util"] }
http-body-util = "0.1"
hyper = "1"
```

**Step 3: Write export endpoint tests**

```rust
// crates/monad-server/tests/export_test.rs
use axum::body::Body;
use http_body_util::BodyExt;
use hyper::Request;
use tower::ServiceExt;
use monad_server::create_app;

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
```

**Step 4: Run tests**

Run: `cd /c/Users/charl/Monad && cargo test -p monad-server --test export_test`
Expected: All 5 tests PASS.

**Step 5: Commit**

```bash
git add crates/monad-server/tests/export_test.rs crates/monad-server/src/lib.rs crates/monad-server/src/main.rs crates/monad-server/Cargo.toml
git commit -m "test: add export endpoint tests — STL, OBJ, STEP, 404, health"
```

---

## Task 5: Add WebSocket Error Handling

**Files:**
- Modify: `crates/monad-server/src/ws.rs`

**Step 1: Improve ws.rs with error responses and ping action**

```rust
// crates/monad-server/src/ws.rs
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
                let cmd = match serde_json::from_str::<WsCommand>(&text) {
                    Ok(cmd) => cmd,
                    Err(e) => {
                        let err = serde_json::json!({
                            "error": format!("Invalid command: {e}")
                        });
                        if socket.send(Message::Text(err.to_string().into())).await.is_err() {
                            break;
                        }
                        continue;
                    }
                };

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
                    "ping" => {
                        let resp = serde_json::json!({"status": "ok"});
                        if socket.send(Message::Text(resp.to_string().into())).await.is_err() {
                            break;
                        }
                    }
                    unknown => {
                        let err = serde_json::json!({
                            "error": format!("Unknown action: {unknown}")
                        });
                        if socket.send(Message::Text(err.to_string().into())).await.is_err() {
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
```

**Step 2: Verify it builds**

Run: `cd /c/Users/charl/Monad && cargo build`
Expected: Compiles with no errors.

**Step 3: Commit**

```bash
git add crates/monad-server/src/ws.rs
git commit -m "fix: add WebSocket error responses and ping action"
```

---

## Task 6: Replace Hand-Rolled Orbit with OrbitControls

**Files:**
- Modify: `frontend/src/viewport/Viewport.tsx`

**Step 1: Rewrite Viewport.tsx with OrbitControls**

```tsx
// frontend/src/viewport/Viewport.tsx
import { useRef, useEffect } from 'react';
import * as THREE from 'three';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';

interface ViewportProps {
  geometry: THREE.BufferGeometry | null;
}

export function Viewport({ geometry }: ViewportProps) {
  const containerRef = useRef<HTMLDivElement>(null);
  const rendererRef = useRef<THREE.WebGLRenderer | null>(null);
  const sceneRef = useRef<THREE.Scene | null>(null);
  const cameraRef = useRef<THREE.PerspectiveCamera | null>(null);
  const controlsRef = useRef<OrbitControls | null>(null);
  const meshRef = useRef<THREE.Mesh | null>(null);

  useEffect(() => {
    if (!containerRef.current) return;

    const scene = new THREE.Scene();
    scene.background = new THREE.Color(0x1a1a2e);
    sceneRef.current = scene;

    const camera = new THREE.PerspectiveCamera(
      60,
      containerRef.current.clientWidth / containerRef.current.clientHeight,
      0.1,
      1000
    );
    camera.position.set(40, 30, 40);
    cameraRef.current = camera;

    const renderer = new THREE.WebGLRenderer({ antialias: true });
    renderer.setSize(containerRef.current.clientWidth, containerRef.current.clientHeight);
    renderer.setPixelRatio(window.devicePixelRatio);
    renderer.toneMapping = THREE.ACESFilmicToneMapping;
    renderer.toneMappingExposure = 1.4;
    containerRef.current.appendChild(renderer.domElement);
    rendererRef.current = renderer;

    // OrbitControls: orbit (left-drag), zoom (scroll), pan (right-drag)
    const controls = new OrbitControls(camera, renderer.domElement);
    controls.enableDamping = true;
    controls.dampingFactor = 0.08;
    controls.target.set(0, 10, 0);
    controls.update();
    controlsRef.current = controls;

    // Lighting: hemisphere ambient + 3-point directional
    const hemi = new THREE.HemisphereLight(0x8899bb, 0x445566, 0.6);
    scene.add(hemi);
    const key = new THREE.DirectionalLight(0xfff0e0, 1.2);
    key.position.set(50, 60, 40);
    scene.add(key);
    const fill = new THREE.DirectionalLight(0x8899cc, 0.5);
    fill.position.set(-40, 10, -30);
    scene.add(fill);
    const rim = new THREE.DirectionalLight(0xaabbff, 0.4);
    rim.position.set(-10, -30, 50);
    scene.add(rim);

    // Grid helper
    const grid = new THREE.GridHelper(100, 20, 0x333355, 0x222244);
    scene.add(grid);

    let animId: number;
    const animate = () => {
      animId = requestAnimationFrame(animate);
      controls.update();
      renderer.render(scene, camera);
    };
    animate();

    const onResize = () => {
      if (!containerRef.current) return;
      camera.aspect = containerRef.current.clientWidth / containerRef.current.clientHeight;
      camera.updateProjectionMatrix();
      renderer.setSize(containerRef.current.clientWidth, containerRef.current.clientHeight);
    };
    window.addEventListener('resize', onResize);

    return () => {
      cancelAnimationFrame(animId);
      controls.dispose();
      renderer.dispose();
      renderer.domElement.remove();
      window.removeEventListener('resize', onResize);
    };
  }, []);

  // Update mesh and auto-center camera
  useEffect(() => {
    if (!sceneRef.current || !cameraRef.current || !controlsRef.current || !geometry) return;

    if (meshRef.current) {
      sceneRef.current.remove(meshRef.current);
      meshRef.current.geometry.dispose();
    }

    const material = new THREE.MeshStandardMaterial({
      color: 0x5a9eff,
      metalness: 0.15,
      roughness: 0.45,
      side: THREE.DoubleSide,
    });

    const mesh = new THREE.Mesh(geometry, material);
    sceneRef.current.add(mesh);
    meshRef.current = mesh;

    // Auto-center camera on mesh bounding box
    geometry.computeBoundingBox();
    const box = geometry.boundingBox;
    if (box) {
      const center = new THREE.Vector3();
      box.getCenter(center);
      const size = new THREE.Vector3();
      box.getSize(size);
      const maxDim = Math.max(size.x, size.y, size.z);
      const distance = maxDim * 1.8;

      controlsRef.current.target.copy(center);
      cameraRef.current.position.set(
        center.x + distance * 0.6,
        center.y + distance * 0.4,
        center.z + distance * 0.6
      );
      controlsRef.current.update();
    }
  }, [geometry]);

  return <div ref={containerRef} style={{ width: '100%', height: '100%' }} />;
}
```

**Step 2: Verify frontend builds**

Run: `cd /c/Users/charl/Monad/frontend && npm run build`
Expected: Build succeeds with no errors.

**Step 3: Commit**

```bash
git add frontend/src/viewport/Viewport.tsx
git commit -m "feat: replace hand-rolled orbit with Three.js OrbitControls + auto-center"
```

---

## Task 7: Add Export UI and Wireframe Toggle to Frontend

**Files:**
- Modify: `frontend/src/App.tsx`

**Step 1: Add export buttons and wireframe toggle**

```tsx
// frontend/src/App.tsx
import { useState, useRef } from 'react';
import { Viewport } from './viewport/Viewport';
import { useMeshWebSocket } from './viewport/useMeshWebSocket';

function App() {
  const { geometry, metadata, connected, requestEigenform } =
    useMeshWebSocket('ws://localhost:3001/ws');
  const [loading, setLoading] = useState(false);
  const [pendingOrder, setPendingOrder] = useState<number | null>(null);
  const [wireframe, setWireframe] = useState(false);
  const currentOrder = useRef<number>(0);

  const handleRequest = (order: number) => {
    setLoading(true);
    setPendingOrder(order);
    currentOrder.current = order;
    requestEigenform(order);
  };

  // Clear loading when we receive new metadata
  if (loading && metadata && metadata.order === pendingOrder) {
    setTimeout(() => { setLoading(false); setPendingOrder(null); }, 0);
  }

  const handleExport = (format: string) => {
    window.open(`http://localhost:3001/export/${currentOrder.current}/${format}`, '_blank');
  };

  return (
    <div style={{ display: 'flex', flexDirection: 'column', height: '100vh', background: '#0a0a1a', color: '#e0e0e0', fontFamily: 'monospace' }}>
      {/* Header */}
      <div style={{ padding: '12px 20px', borderBottom: '1px solid #333', display: 'flex', alignItems: 'center', gap: '20px' }}>
        <h1 style={{ margin: 0, fontSize: '18px', letterSpacing: '2px' }}>MONAD</h1>
        <span style={{ fontSize: '12px', color: connected ? '#4a9' : '#a44' }}>
          {connected ? 'Connected' : 'Disconnected'}
        </span>
        {loading && (
          <span style={{ fontSize: '12px', color: '#fa0', animation: 'pulse 1.5s infinite' }}>
            Computing mesh...
          </span>
        )}
        {!loading && metadata && (
          <span style={{ fontSize: '12px', color: '#888' }}>
            {metadata.name} | {metadata.vertices} vertices | {metadata.triangles} triangles
          </span>
        )}
      </div>

      {/* Main area */}
      <div style={{ flex: 1, display: 'flex' }}>
        {/* Sidebar */}
        <div style={{ width: '200px', padding: '16px', borderRight: '1px solid #333', display: 'flex', flexDirection: 'column', gap: '16px' }}>
          {/* Eigenform selector */}
          <div>
            <h3 style={{ margin: '0 0 12px', fontSize: '13px', color: '#888' }}>EIGENFORMS</h3>
            {[
              { order: 0, name: 'Sphere', label: 'Order 0 — Primitive' },
              { order: 1, name: 'Cone', label: 'Order 1 — Rigid Transport' },
              { order: 2, name: 'Helix', label: 'Order 2 — Frame Transport' },
              { order: 3, name: 'Horn', label: 'Order 3 — Section Evolution' },
            ].map(({ order, name, label }) => (
              <button
                key={order}
                onClick={() => handleRequest(order)}
                disabled={loading}
                style={{
                  display: 'block',
                  width: '100%',
                  padding: '10px',
                  marginBottom: '8px',
                  background: metadata?.order === order ? '#1a3a5c' : '#1a1a2e',
                  border: `1px solid ${metadata?.order === order ? '#4a9eff' : '#333'}`,
                  color: loading ? '#666' : '#e0e0e0',
                  cursor: loading ? 'wait' : 'pointer',
                  textAlign: 'left',
                  borderRadius: '4px',
                  fontFamily: 'monospace',
                  fontSize: '12px',
                  opacity: loading && pendingOrder === order ? 0.7 : 1,
                }}
              >
                <strong>{name}</strong>
                {loading && pendingOrder === order && ' ...'}
                <br />
                <span style={{ color: '#888', fontSize: '10px' }}>{label}</span>
              </button>
            ))}
          </div>

          {/* Export buttons */}
          <div>
            <h3 style={{ margin: '0 0 12px', fontSize: '13px', color: '#888' }}>EXPORT</h3>
            {['STL', 'OBJ', 'STEP'].map((format) => (
              <button
                key={format}
                onClick={() => handleExport(format.toLowerCase())}
                disabled={!metadata || loading}
                style={{
                  display: 'block',
                  width: '100%',
                  padding: '8px',
                  marginBottom: '6px',
                  background: '#1a1a2e',
                  border: '1px solid #333',
                  color: !metadata || loading ? '#555' : '#e0e0e0',
                  cursor: !metadata || loading ? 'not-allowed' : 'pointer',
                  borderRadius: '4px',
                  fontFamily: 'monospace',
                  fontSize: '12px',
                }}
              >
                {format}
              </button>
            ))}
          </div>

          {/* View controls */}
          <div>
            <h3 style={{ margin: '0 0 12px', fontSize: '13px', color: '#888' }}>VIEW</h3>
            <button
              onClick={() => setWireframe(w => !w)}
              style={{
                display: 'block',
                width: '100%',
                padding: '8px',
                background: wireframe ? '#1a3a5c' : '#1a1a2e',
                border: `1px solid ${wireframe ? '#4a9eff' : '#333'}`,
                color: '#e0e0e0',
                cursor: 'pointer',
                borderRadius: '4px',
                fontFamily: 'monospace',
                fontSize: '12px',
              }}
            >
              Wireframe {wireframe ? 'ON' : 'OFF'}
            </button>
          </div>
        </div>

        {/* 3D Viewport */}
        <div style={{ flex: 1 }}>
          <Viewport geometry={geometry} wireframe={wireframe} />
        </div>
      </div>

      <style>{`
        @keyframes pulse {
          0%, 100% { opacity: 1; }
          50% { opacity: 0.4; }
        }
      `}</style>
    </div>
  );
}

export default App;
```

**Step 2: Add wireframe prop to Viewport**

In `frontend/src/viewport/Viewport.tsx`, update the interface and material:

```tsx
interface ViewportProps {
  geometry: THREE.BufferGeometry | null;
  wireframe?: boolean;
}
```

Accept `wireframe` in the component signature:

```tsx
export function Viewport({ geometry, wireframe = false }: ViewportProps) {
```

Add a `useEffect` for wireframe changes:

```tsx
// Add after the geometry useEffect
useEffect(() => {
  if (meshRef.current) {
    (meshRef.current.material as THREE.MeshStandardMaterial).wireframe = wireframe;
  }
}, [wireframe]);
```

**Step 3: Verify frontend builds**

Run: `cd /c/Users/charl/Monad/frontend && npm run build`
Expected: Build succeeds with no errors.

**Step 4: Commit**

```bash
git add frontend/src/App.tsx frontend/src/viewport/Viewport.tsx
git commit -m "feat: add export buttons, wireframe toggle, and loading animation"
```

---

## Task 8: Run Full Test Suite and Verify

**Step 1: Run all Rust tests**

Run: `cd /c/Users/charl/Monad && cargo test --workspace -- --test-threads=1`
Expected: All tests PASS (eigenform tests + export tests).

**Step 2: Verify server starts**

Run: `cd /c/Users/charl/Monad && cargo run -p monad-server &`
Expected: "Monad server listening on 0.0.0.0:3001"

**Step 3: Verify health endpoint**

Run: `curl http://localhost:3001/health`
Expected: `ok`

**Step 4: Verify export endpoint**

Run: `curl -o /tmp/test.stl http://localhost:3001/export/0/stl && ls -la /tmp/test.stl`
Expected: File downloaded with size > 0 bytes.

**Step 5: Verify frontend builds**

Run: `cd /c/Users/charl/Monad/frontend && npm run build`
Expected: Build succeeds.

**Step 6: Kill background server**

Run: `kill %1` (or the PID from step 2)

**Step 7: Final commit if any fixes were needed**

```bash
git add -A
git commit -m "fix: resolve issues found during integration verification"
```

(Only if changes were needed. Skip if everything passed clean.)

---

## Acceptance Criteria Checklist

After completing all tasks:

- [ ] `cargo test --workspace` passes all tests
- [ ] `cargo run -p monad-server` starts the WebSocket server
- [ ] `npm run build` (in `frontend/`) succeeds
- [ ] GET `/health` returns "ok"
- [ ] GET `/export/0/stl` downloads a valid STL file
- [ ] GET `/export/0/obj` downloads a valid OBJ file
- [ ] GET `/export/0/step` downloads a valid STEP file
- [ ] GET `/export/0/xyz` returns 404
- [ ] Eigenforms 0-3 generate valid meshes via WebSocket
- [ ] OrbitControls provide orbit, zoom, and pan
- [ ] Camera auto-centers on loaded meshes
- [ ] Wireframe toggle works
- [ ] Export buttons trigger downloads
