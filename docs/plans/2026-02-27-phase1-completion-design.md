# Phase 1 Completion Design — Monad CAD

**Date:** 2026-02-27
**Goal:** Complete the Phase 1 vertical slice so Monad is a solid eigenform prover with tests, file export, and a polished viewport.

**Context:** The SDF engine has been extracted to Crusst (6,682 LOC, 61 tests). Monad depends on Crusst via git. The eigenform server (Axum WebSocket) and React/Three.js frontend work but lack tests, export capabilities, and viewport polish.

---

## Architecture

No new crates. Additions to `monad-server`:

```
crates/monad-server/src/
├── main.rs          # Routes: existing WS + new REST export routes
├── ws.rs            # WebSocket handler (improved error handling)
├── eigenforms.rs    # Eigenform generators (unchanged)
├── export.rs        # NEW — REST handlers for STL/OBJ/STEP download
└── lib.rs           # NEW — re-exports for integration test access
```

Frontend structure unchanged (modifications to existing files only).

---

## Vertical Slice 1: File Export (STL/OBJ/STEP)

### Backend — `export.rs`

REST endpoints:

| Route | Method | Response |
|-------|--------|----------|
| `/export/:order/stl` | GET | Binary STL file download |
| `/export/:order/obj` | GET | Wavefront OBJ text download |
| `/export/:order/step` | GET | STEP AP203 file download |

Each endpoint:
1. Calls `generate_eigenform(order)` to produce a `TriangleMesh`
2. Writes to a temp file using Crusst's export functions
3. Streams the file back with `Content-Type` and `Content-Disposition: attachment` headers
4. Cleans up the temp file

### Frontend — Export UI

- Export buttons (STL / OBJ / STEP) in the sidebar, below the eigenform selector
- Only enabled when a mesh is loaded
- Click triggers browser download via REST endpoint (`window.location.href`)

### Tests

- `test_export_stl_returns_valid_binary` — 200 status, binary STL magic header
- `test_export_obj_returns_text` — 200 status, starts with `v ` vertex lines
- `test_export_step_returns_valid` — 200 status, contains `ISO-10303-21`
- `test_export_invalid_format_returns_404` — 404 for unsupported format
- `test_export_invalid_order_returns_valid` — fallback order produces mesh

---

## Vertical Slice 2: WebSocket Robustness + Integration Tests

### Backend improvements

- Send JSON error messages for invalid commands (instead of silent ignore)
- Add `ping` action that responds with `{"status": "ok"}`

### Tests

- `test_eigenform_generation_all_orders` — orders 0-3 each produce >100 triangles
- `test_auto_resolution_returns_sane_values` — resolution in 64-200 range
- `test_websocket_eigenform_roundtrip` — connect, send request, receive binary + JSON
- `test_health_endpoint` — GET /health returns "ok"

---

## Vertical Slice 3: Frontend Polish

### Camera Controls

- Replace hand-rolled mouse handler with Three.js OrbitControls (`three/addons/controls/OrbitControls.js`)
- Orbit (left-drag), zoom (scroll), pan (right-drag / middle-drag)
- Enable damping for smooth movement
- Auto-center camera on mesh bounding box when new mesh arrives

### Visual Improvements

- Loading animation while mesh is computing (pulsing text or spinner)
- Wireframe toggle button
- Responsive sidebar (collapse on narrow screens)

### Export UI Integration

- Format buttons wired to Slice 1 REST endpoints
- Download progress indication

---

## Acceptance Criteria (Phase 1 Complete)

- [ ] `cargo test --workspace` passes all tests (eigenform, WebSocket, export)
- [ ] `cargo run -p monad-server` starts the server
- [ ] `npm run dev` (in `frontend/`) starts the React app
- [ ] Clicking each eigenform (Sphere, Cone, Helix, Horn) renders the correct 3D shape
- [ ] STL, OBJ, and STEP files can be downloaded for all eigenforms
- [ ] All eigenforms are visually correct
- [ ] OrbitControls provide orbit, zoom, and pan
- [ ] Camera auto-centers on loaded meshes

---

## Conventions

- Commit style: `type: description` (feat/fix/test/refactor)
- Always prefer Rust over alternatives when possible
- Export formats for Phase 1: STL, OBJ, STEP (IGES and DXF deferred to Phase 2+)
- Crusst dependency via git: `crusst = { git = "https://github.com/crussella0129/crusst.git" }`
