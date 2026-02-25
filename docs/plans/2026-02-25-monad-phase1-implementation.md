# Monad Phase 1: Orders of Morphology Prover — Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Build a working vertical slice that proves the Orders of Morphology framework: a pure Rust SDF engine that evaluates the universal shape equation `S(s,t) = P(t) + F(s,t)(C(s))` for Orders 0-3, extracts triangle meshes, serves them over WebSocket, and renders them in a Three.js viewport.

**Architecture:** Rust workspace with `monad-sdf` (SDF primitives, CSG, transport, mesh extraction), `monad-server` (Axum WebSocket), and a React + Three.js frontend. No OCCT in Phase 1 — pure Rust + TypeScript. The eigenforms (cone, helix, horn) are the acceptance criteria.

**Tech Stack:** Rust 1.93, `nalgebra`, `rayon`, `isosurface`, Axum, tokio, React 19, Three.js, Vite, WebSocket (binary mesh protocol)

**Prerequisites:**
- Rust toolchain installed (`rustup`)
- Node.js 20+ and npm
- Git

**Phase Map:**
- **Phase 1 (this plan):** SDF engine + Orders 0-3 + minimal viewer = "prover"
- Phase 2: OCCT C++ shim + BRep integration + STEP export
- Phase 3: Parametric engine (timeline, params, DAG) + DSL parser
- Phase 4: Full frontend (node graph, sketch view, command bar, timeline panel)
- Phase 5: Order 4 (reaction-diffusion) + GPU exploration (wgpu) + generative design

---

## Task 1: Initialize Cargo Workspace

**Files:**
- Create: `Cargo.toml` (workspace root)
- Create: `crates/monad-sdf/Cargo.toml`
- Create: `crates/monad-sdf/src/lib.rs`
- Create: `crates/monad-server/Cargo.toml`
- Create: `crates/monad-server/src/main.rs`
- Create: `.gitignore`

**Step 1: Create workspace Cargo.toml**

```toml
# Cargo.toml (workspace root, in Monad/)
[workspace]
resolver = "2"
members = [
    "crates/monad-sdf",
    "crates/monad-server",
]

[workspace.package]
version = "0.1.0"
edition = "2024"
license = "GPL-3.0"
```

**Step 2: Create monad-sdf crate**

```toml
# crates/monad-sdf/Cargo.toml
[package]
name = "monad-sdf"
version.workspace = true
edition.workspace = true

[dependencies]
nalgebra = "0.33"
rayon = "1.10"
isosurface = "0.7"

[dev-dependencies]
approx = "0.5"
```

```rust
// crates/monad-sdf/src/lib.rs
pub mod primitives;
pub mod csg;
```

Create stub module files:

```rust
// crates/monad-sdf/src/primitives.rs
// SDF primitive functions

// crates/monad-sdf/src/csg.rs
// CSG boolean operations
```

**Step 3: Create monad-server crate**

```toml
# crates/monad-server/Cargo.toml
[package]
name = "monad-server"
version.workspace = true
edition.workspace = true

[dependencies]
monad-sdf = { path = "../monad-sdf" }
axum = { version = "0.8", features = ["ws"] }
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tower-http = { version = "0.6", features = ["cors"] }
```

```rust
// crates/monad-server/src/main.rs
#[tokio::main]
async fn main() {
    println!("Monad server starting...");
}
```

**Step 4: Create .gitignore**

```gitignore
# .gitignore (add to existing or create)
/target/
node_modules/
dist/
*.swp
*.swo
.DS_Store
```

**Step 5: Verify workspace builds**

Run: `cd /c/Users/charl/Monad && cargo build`
Expected: Compiles with no errors.

**Step 6: Commit**

```bash
git add Cargo.toml crates/ .gitignore
git commit -m "feat: initialize Cargo workspace with monad-sdf and monad-server"
```

---

## Task 2: SDF Primitives — Sphere, Box, Cylinder

**Files:**
- Modify: `crates/monad-sdf/src/primitives.rs`
- Create: `crates/monad-sdf/tests/primitives_test.rs`

**Reference:** Inigo Quilez SDF formulas — https://iquilezles.org/articles/distfunctions/

**Step 1: Write failing tests for SDF primitives**

```rust
// crates/monad-sdf/tests/primitives_test.rs
use approx::assert_relative_eq;
use nalgebra::Vector3;
use monad_sdf::primitives::{sdf_sphere, sdf_box, sdf_cylinder};

#[test]
fn sphere_center_is_negative() {
    // Point at center of unit sphere should be -1.0 (inside)
    let d = sdf_sphere(Vector3::zeros(), Vector3::zeros(), 1.0);
    assert_relative_eq!(d, -1.0, epsilon = 1e-6);
}

#[test]
fn sphere_surface_is_zero() {
    // Point on surface should be 0.0
    let d = sdf_sphere(Vector3::new(1.0, 0.0, 0.0), Vector3::zeros(), 1.0);
    assert_relative_eq!(d, 0.0, epsilon = 1e-6);
}

#[test]
fn sphere_outside_is_positive() {
    // Point outside should be positive
    let d = sdf_sphere(Vector3::new(3.0, 0.0, 0.0), Vector3::zeros(), 1.0);
    assert_relative_eq!(d, 2.0, epsilon = 1e-6);
}

#[test]
fn box_center_is_negative() {
    let d = sdf_box(Vector3::zeros(), Vector3::zeros(), Vector3::new(1.0, 1.0, 1.0));
    assert!(d < 0.0);
}

#[test]
fn box_corner_distance() {
    // Point at corner of unit box should be on surface
    let d = sdf_box(Vector3::new(1.0, 0.0, 0.0), Vector3::zeros(), Vector3::new(1.0, 1.0, 1.0));
    assert_relative_eq!(d, 0.0, epsilon = 1e-6);
}

#[test]
fn box_outside_is_positive() {
    let d = sdf_box(Vector3::new(3.0, 0.0, 0.0), Vector3::zeros(), Vector3::new(1.0, 1.0, 1.0));
    assert_relative_eq!(d, 2.0, epsilon = 1e-6);
}

#[test]
fn cylinder_on_axis_is_negative() {
    // Point on the axis of a cylinder with radius 5, height 10
    let d = sdf_cylinder(
        Vector3::new(0.0, 0.0, 5.0),  // point on axis, inside height
        Vector3::zeros(),               // base center
        Vector3::new(0.0, 0.0, 1.0),   // axis direction
        5.0,                            // radius
        10.0,                           // height
    );
    assert!(d < 0.0);
}

#[test]
fn cylinder_outside_radially() {
    let d = sdf_cylinder(
        Vector3::new(10.0, 0.0, 5.0),
        Vector3::zeros(),
        Vector3::new(0.0, 0.0, 1.0),
        5.0,
        10.0,
    );
    assert_relative_eq!(d, 5.0, epsilon = 1e-6);
}
```

**Step 2: Run tests to verify they fail**

Run: `cd /c/Users/charl/Monad && cargo test -p monad-sdf --test primitives_test`
Expected: FAIL — functions not found.

**Step 3: Implement SDF primitives**

```rust
// crates/monad-sdf/src/primitives.rs
use nalgebra::Vector3;

/// Signed distance to a sphere.
/// Negative inside, zero on surface, positive outside.
pub fn sdf_sphere(point: Vector3<f64>, center: Vector3<f64>, radius: f64) -> f64 {
    (point - center).norm() - radius
}

/// Signed distance to an axis-aligned box.
/// `half_extents` is the half-size in each dimension.
pub fn sdf_box(point: Vector3<f64>, center: Vector3<f64>, half_extents: Vector3<f64>) -> f64 {
    let d = (point - center).abs() - half_extents;
    let outside = Vector3::new(d.x.max(0.0), d.y.max(0.0), d.z.max(0.0)).norm();
    let inside = d.x.max(d.y).max(d.z).min(0.0);
    outside + inside
}

/// Signed distance to a capped cylinder.
/// `base` is the center of the bottom cap, `axis` is the unit direction,
/// `radius` is the cross-section radius, `height` is the length along axis.
pub fn sdf_cylinder(
    point: Vector3<f64>,
    base: Vector3<f64>,
    axis: Vector3<f64>,
    radius: f64,
    height: f64,
) -> f64 {
    let p = point - base;
    let along = p.dot(&axis);
    let perp = (p - axis * along).norm();

    let d_radial = perp - radius;
    let d_axial = along.abs() - height / 2.0;
    // Shift along to measure from center of height
    let d_axial = (along - height / 2.0).abs() - height / 2.0;

    if d_radial > 0.0 && d_axial > 0.0 {
        (d_radial * d_radial + d_axial * d_axial).sqrt()
    } else {
        d_radial.max(d_axial)
    }
}
```

**Step 4: Run tests to verify they pass**

Run: `cd /c/Users/charl/Monad && cargo test -p monad-sdf --test primitives_test`
Expected: All 8 tests PASS.

**Step 5: Commit**

```bash
git add crates/monad-sdf/
git commit -m "feat: add SDF primitives — sphere, box, cylinder"
```

---

## Task 3: CSG Boolean Operations

**Files:**
- Modify: `crates/monad-sdf/src/csg.rs`
- Create: `crates/monad-sdf/tests/csg_test.rs`

**Step 1: Write failing tests**

```rust
// crates/monad-sdf/tests/csg_test.rs
use approx::assert_relative_eq;
use nalgebra::Vector3;
use monad_sdf::primitives::sdf_sphere;
use monad_sdf::csg::{union, intersection, difference, smooth_union};

#[test]
fn union_takes_minimum() {
    let a = sdf_sphere(Vector3::new(2.0, 0.0, 0.0), Vector3::zeros(), 1.0);       // d=1.0
    let b = sdf_sphere(Vector3::new(2.0, 0.0, 0.0), Vector3::new(5.0, 0.0, 0.0), 1.0); // d=2.0
    assert_relative_eq!(union(a, b), 1.0, epsilon = 1e-6);
}

#[test]
fn intersection_takes_maximum() {
    let a = sdf_sphere(Vector3::new(0.5, 0.0, 0.0), Vector3::zeros(), 1.0);       // d=-0.5
    let b = sdf_sphere(Vector3::new(0.5, 0.0, 0.0), Vector3::new(1.0, 0.0, 0.0), 1.0); // d=-0.5
    assert_relative_eq!(intersection(a, b), -0.5, epsilon = 1e-6);
}

#[test]
fn difference_subtracts() {
    // Point inside A but also inside B → should be outside the result
    let a = sdf_sphere(Vector3::zeros(), Vector3::zeros(), 2.0);                   // d=-2.0
    let b = sdf_sphere(Vector3::zeros(), Vector3::zeros(), 1.0);                   // d=-1.0
    let d = difference(a, b);
    assert!(d > 0.0, "Point inside both should be outside A-B");
}

#[test]
fn smooth_union_blends() {
    let a = 1.0_f64;
    let b = 1.0_f64;
    let k = 0.5;
    let d = smooth_union(a, b, k);
    // Smooth union should be less than min(a,b) due to blending
    assert!(d < a.min(b), "Smooth union should blend below minimum");
}
```

**Step 2: Run tests to verify they fail**

Run: `cargo test -p monad-sdf --test csg_test`
Expected: FAIL — functions not found.

**Step 3: Implement CSG operations**

```rust
// crates/monad-sdf/src/csg.rs

/// CSG union: the combined volume of both shapes.
pub fn union(d1: f64, d2: f64) -> f64 {
    d1.min(d2)
}

/// CSG intersection: only the overlapping volume.
pub fn intersection(d1: f64, d2: f64) -> f64 {
    d1.max(d2)
}

/// CSG difference: A minus B.
pub fn difference(d1: f64, d2: f64) -> f64 {
    d1.max(-d2)
}

/// Smooth union with blending radius k.
/// Produces a fillet-like blend between two shapes.
pub fn smooth_union(d1: f64, d2: f64, k: f64) -> f64 {
    let h = (0.5 + 0.5 * (d2 - d1) / k).clamp(0.0, 1.0);
    d2 * (1.0 - h) + d1 * h - k * h * (1.0 - h)
}

/// Smooth intersection with blending radius k.
pub fn smooth_intersection(d1: f64, d2: f64, k: f64) -> f64 {
    let h = (0.5 - 0.5 * (d2 - d1) / k).clamp(0.0, 1.0);
    d2 * (1.0 - h) + d1 * h + k * h * (1.0 - h)
}

/// Smooth difference with blending radius k.
pub fn smooth_difference(d1: f64, d2: f64, k: f64) -> f64 {
    smooth_intersection(d1, -d2, k)
}
```

**Step 4: Run tests to verify they pass**

Run: `cargo test -p monad-sdf --test csg_test`
Expected: All 4 tests PASS.

**Step 5: Commit**

```bash
git add crates/monad-sdf/
git commit -m "feat: add CSG boolean operations — union, intersection, difference, smooth variants"
```

---

## Task 4: SDF Trait + Composable Shape Objects

**Files:**
- Create: `crates/monad-sdf/src/shape.rs`
- Create: `crates/monad-sdf/tests/shape_test.rs`
- Modify: `crates/monad-sdf/src/lib.rs`

**Step 1: Write failing tests**

```rust
// crates/monad-sdf/tests/shape_test.rs
use approx::assert_relative_eq;
use nalgebra::Vector3;
use monad_sdf::shape::{Sdf, Sphere, Box3, Union, Difference};

#[test]
fn sphere_shape_evaluates() {
    let s = Sphere::new(Vector3::zeros(), 5.0);
    assert_relative_eq!(s.evaluate(Vector3::zeros()), -5.0, epsilon = 1e-6);
    assert_relative_eq!(s.evaluate(Vector3::new(5.0, 0.0, 0.0)), 0.0, epsilon = 1e-6);
}

#[test]
fn union_shape_combines() {
    let a = Sphere::new(Vector3::zeros(), 1.0);
    let b = Sphere::new(Vector3::new(3.0, 0.0, 0.0), 1.0);
    let u = Union::new(a, b);
    // Point at origin is inside A (d=-1), outside B (d=2), union = min = -1
    assert_relative_eq!(u.evaluate(Vector3::zeros()), -1.0, epsilon = 1e-6);
}

#[test]
fn difference_shape_subtracts() {
    let outer = Sphere::new(Vector3::zeros(), 2.0);
    let inner = Sphere::new(Vector3::zeros(), 1.0);
    let shell = Difference::new(outer, inner);
    // Point at center: outer=-2, inner=-1, diff = max(-2, 1) = 1 → outside
    assert!(shell.evaluate(Vector3::zeros()) > 0.0);
    // Point at radius 1.5: outer=-0.5, inner=0.5, diff = max(-0.5, -0.5) = -0.5 → inside
    assert!(shell.evaluate(Vector3::new(1.5, 0.0, 0.0)) < 0.0);
}
```

**Step 2: Run tests to verify they fail**

Run: `cargo test -p monad-sdf --test shape_test`
Expected: FAIL.

**Step 3: Implement the Sdf trait and shape types**

```rust
// crates/monad-sdf/src/shape.rs
use nalgebra::Vector3;
use crate::primitives;
use crate::csg;

/// Trait for any object that can evaluate a signed distance.
pub trait Sdf: Send + Sync {
    fn evaluate(&self, point: Vector3<f64>) -> f64;
}

pub struct Sphere {
    pub center: Vector3<f64>,
    pub radius: f64,
}

impl Sphere {
    pub fn new(center: Vector3<f64>, radius: f64) -> Self {
        Self { center, radius }
    }
}

impl Sdf for Sphere {
    fn evaluate(&self, point: Vector3<f64>) -> f64 {
        primitives::sdf_sphere(point, self.center, self.radius)
    }
}

pub struct Box3 {
    pub center: Vector3<f64>,
    pub half_extents: Vector3<f64>,
}

impl Box3 {
    pub fn new(center: Vector3<f64>, half_extents: Vector3<f64>) -> Self {
        Self { center, half_extents }
    }
}

impl Sdf for Box3 {
    fn evaluate(&self, point: Vector3<f64>) -> f64 {
        primitives::sdf_box(point, self.center, self.half_extents)
    }
}

pub struct Union<A: Sdf, B: Sdf> {
    pub a: A,
    pub b: B,
}

impl<A: Sdf, B: Sdf> Union<A, B> {
    pub fn new(a: A, b: B) -> Self {
        Self { a, b }
    }
}

impl<A: Sdf, B: Sdf> Sdf for Union<A, B> {
    fn evaluate(&self, point: Vector3<f64>) -> f64 {
        csg::union(self.a.evaluate(point), self.b.evaluate(point))
    }
}

pub struct Intersection<A: Sdf, B: Sdf> {
    pub a: A,
    pub b: B,
}

impl<A: Sdf, B: Sdf> Intersection<A, B> {
    pub fn new(a: A, b: B) -> Self {
        Self { a, b }
    }
}

impl<A: Sdf, B: Sdf> Sdf for Intersection<A, B> {
    fn evaluate(&self, point: Vector3<f64>) -> f64 {
        csg::intersection(self.a.evaluate(point), self.b.evaluate(point))
    }
}

pub struct Difference<A: Sdf, B: Sdf> {
    pub a: A,
    pub b: B,
}

impl<A: Sdf, B: Sdf> Difference<A, B> {
    pub fn new(a: A, b: B) -> Self {
        Self { a, b }
    }
}

impl<A: Sdf, B: Sdf> Sdf for Difference<A, B> {
    fn evaluate(&self, point: Vector3<f64>) -> f64 {
        csg::difference(self.a.evaluate(point), self.b.evaluate(point))
    }
}
```

Update `lib.rs`:
```rust
// crates/monad-sdf/src/lib.rs
pub mod primitives;
pub mod csg;
pub mod shape;
```

**Step 4: Run tests**

Run: `cargo test -p monad-sdf --test shape_test`
Expected: All 3 tests PASS.

**Step 5: Commit**

```bash
git add crates/monad-sdf/
git commit -m "feat: add Sdf trait and composable shape types — Sphere, Box3, Union, Difference"
```

---

## Task 5: Mesh Extraction via Marching Cubes

**Files:**
- Create: `crates/monad-sdf/src/mesh.rs`
- Create: `crates/monad-sdf/tests/mesh_test.rs`
- Modify: `crates/monad-sdf/src/lib.rs`

**Step 1: Write failing tests**

```rust
// crates/monad-sdf/tests/mesh_test.rs
use nalgebra::Vector3;
use monad_sdf::shape::{Sdf, Sphere};
use monad_sdf::mesh::{extract_mesh, TriangleMesh};

#[test]
fn sphere_mesh_has_triangles() {
    let sphere = Sphere::new(Vector3::zeros(), 5.0);
    let bbox_min = Vector3::new(-6.0, -6.0, -6.0);
    let bbox_max = Vector3::new(6.0, 6.0, 6.0);
    let mesh = extract_mesh(&sphere, bbox_min, bbox_max, 32);

    assert!(mesh.vertices.len() > 10, "Mesh should have many vertices");
    assert!(mesh.indices.len() > 10, "Mesh should have many triangles");
    assert_eq!(mesh.indices.len() % 3, 0, "Index count must be multiple of 3");
}

#[test]
fn sphere_mesh_vertices_near_surface() {
    let sphere = Sphere::new(Vector3::zeros(), 5.0);
    let bbox_min = Vector3::new(-6.0, -6.0, -6.0);
    let bbox_max = Vector3::new(6.0, 6.0, 6.0);
    let mesh = extract_mesh(&sphere, bbox_min, bbox_max, 64);

    // All vertices should be approximately on the sphere surface (radius 5)
    for v in &mesh.vertices {
        let dist = v.norm();
        assert!(
            (dist - 5.0).abs() < 0.5,
            "Vertex at distance {dist} should be near radius 5.0"
        );
    }
}

#[test]
fn mesh_normals_computed() {
    let sphere = Sphere::new(Vector3::zeros(), 5.0);
    let bbox_min = Vector3::new(-6.0, -6.0, -6.0);
    let bbox_max = Vector3::new(6.0, 6.0, 6.0);
    let mesh = extract_mesh(&sphere, bbox_min, bbox_max, 32);

    assert_eq!(mesh.normals.len(), mesh.vertices.len(), "Normal per vertex");
    for n in &mesh.normals {
        let len = n.norm();
        assert!(
            (len - 1.0).abs() < 0.01,
            "Normals should be unit length, got {len}"
        );
    }
}
```

**Step 2: Run tests to verify they fail**

Run: `cargo test -p monad-sdf --test mesh_test`
Expected: FAIL.

**Step 3: Implement mesh extraction**

```rust
// crates/monad-sdf/src/mesh.rs
use nalgebra::Vector3;
use isosurface::{marching_cubes, source::Source};
use crate::shape::Sdf;

/// Triangle mesh output: vertices, normals, and triangle indices.
pub struct TriangleMesh {
    pub vertices: Vec<Vector3<f64>>,
    pub normals: Vec<Vector3<f64>>,
    pub indices: Vec<u32>,
}

impl TriangleMesh {
    /// Serialize to a flat binary buffer for WebSocket transfer.
    /// Format: [vertex_count: u32][vertices: f32*3*n][normals: f32*3*n][index_count: u32][indices: u32*m]
    pub fn to_binary(&self) -> Vec<u8> {
        let mut buf = Vec::new();
        let nv = self.vertices.len() as u32;
        let ni = self.indices.len() as u32;

        buf.extend_from_slice(&nv.to_le_bytes());
        for v in &self.vertices {
            buf.extend_from_slice(&(v.x as f32).to_le_bytes());
            buf.extend_from_slice(&(v.y as f32).to_le_bytes());
            buf.extend_from_slice(&(v.z as f32).to_le_bytes());
        }
        for n in &self.normals {
            buf.extend_from_slice(&(n.x as f32).to_le_bytes());
            buf.extend_from_slice(&(n.y as f32).to_le_bytes());
            buf.extend_from_slice(&(n.z as f32).to_le_bytes());
        }
        buf.extend_from_slice(&ni.to_le_bytes());
        for i in &self.indices {
            buf.extend_from_slice(&i.to_le_bytes());
        }
        buf
    }
}

/// Adapter that bridges our Sdf trait to the isosurface crate's Source trait.
struct SdfSource<'a, S: Sdf> {
    sdf: &'a S,
    bbox_min: Vector3<f64>,
    bbox_max: Vector3<f64>,
    resolution: usize,
}

impl<S: Sdf> Source for SdfSource<'_, S> {
    fn sample(&self, x: f32, y: f32, z: f32) -> f32 {
        // isosurface gives us coordinates in [0, 1] range
        let point = Vector3::new(
            self.bbox_min.x + (x as f64) * (self.bbox_max.x - self.bbox_min.x),
            self.bbox_min.y + (y as f64) * (self.bbox_max.y - self.bbox_min.y),
            self.bbox_min.z + (z as f64) * (self.bbox_max.z - self.bbox_min.z),
        );
        self.sdf.evaluate(point) as f32
    }
}

/// Extract a triangle mesh from an SDF using marching cubes.
///
/// - `sdf`: The signed distance function to extract.
/// - `bbox_min`, `bbox_max`: Bounding box of the evaluation region.
/// - `resolution`: Number of grid cells per axis (e.g., 64 = 64x64x64 grid).
pub fn extract_mesh<S: Sdf>(
    sdf: &S,
    bbox_min: Vector3<f64>,
    bbox_max: Vector3<f64>,
    resolution: usize,
) -> TriangleMesh {
    let source = SdfSource {
        sdf,
        bbox_min,
        bbox_max,
        resolution,
    };

    let mut mc_vertices: Vec<[f32; 3]> = Vec::new();
    let mut mc_indices: Vec<u32> = Vec::new();

    marching_cubes::marching_cubes(
        &source,
        resolution,
        |vertex| {
            mc_vertices.push(vertex.position);
        },
        |tri| {
            mc_indices.push(tri.a as u32);
            mc_indices.push(tri.b as u32);
            mc_indices.push(tri.c as u32);
        },
    );

    // Convert to nalgebra vectors in world coordinates
    let size = bbox_max - bbox_min;
    let vertices: Vec<Vector3<f64>> = mc_vertices
        .iter()
        .map(|v| {
            Vector3::new(
                bbox_min.x + v[0] as f64 * size.x,
                bbox_min.y + v[1] as f64 * size.y,
                bbox_min.z + v[2] as f64 * size.z,
            )
        })
        .collect();

    // Compute face normals, then average per-vertex normals
    let mut normals = vec![Vector3::zeros(); vertices.len()];
    for chunk in mc_indices.chunks(3) {
        if chunk.len() == 3 {
            let (a, b, c) = (chunk[0] as usize, chunk[1] as usize, chunk[2] as usize);
            let e1 = vertices[b] - vertices[a];
            let e2 = vertices[c] - vertices[a];
            let face_normal = e1.cross(&e2);
            normals[a] += face_normal;
            normals[b] += face_normal;
            normals[c] += face_normal;
        }
    }
    for n in &mut normals {
        let len = n.norm();
        if len > 1e-10 {
            *n /= len;
        }
    }

    TriangleMesh {
        vertices,
        normals,
        indices: mc_indices,
    }
}
```

Update `lib.rs`:
```rust
pub mod primitives;
pub mod csg;
pub mod shape;
pub mod mesh;
```

**Step 4: Run tests**

Run: `cargo test -p monad-sdf --test mesh_test`
Expected: All 3 tests PASS.

**Note:** The `isosurface` crate API may differ slightly from what's shown. If the API uses a different callback signature, adapt the `extract_mesh` function to match. Check `isosurface` docs with `cargo doc -p isosurface --open`.

**Step 5: Commit**

```bash
git add crates/monad-sdf/
git commit -m "feat: add mesh extraction via marching cubes — isosurface crate integration"
```

---

## Task 6: Path Abstractions — Line, Helix, Spiral

**Files:**
- Create: `crates/monad-sdf/src/path.rs`
- Create: `crates/monad-sdf/tests/path_test.rs`
- Modify: `crates/monad-sdf/src/lib.rs`

**Step 1: Write failing tests**

```rust
// crates/monad-sdf/tests/path_test.rs
use approx::assert_relative_eq;
use nalgebra::Vector3;
use monad_sdf::path::{Path, LinePath, HelixPath, SpiralPath};
use std::f64::consts::PI;

#[test]
fn line_path_endpoints() {
    let line = LinePath::new(Vector3::zeros(), Vector3::new(0.0, 0.0, 10.0));
    let start = line.point(0.0);
    let end = line.point(1.0);
    assert_relative_eq!(start, Vector3::zeros(), epsilon = 1e-6);
    assert_relative_eq!(end, Vector3::new(0.0, 0.0, 10.0), epsilon = 1e-6);
}

#[test]
fn line_path_midpoint() {
    let line = LinePath::new(Vector3::zeros(), Vector3::new(10.0, 0.0, 0.0));
    let mid = line.point(0.5);
    assert_relative_eq!(mid, Vector3::new(5.0, 0.0, 0.0), epsilon = 1e-6);
}

#[test]
fn line_path_tangent_is_constant() {
    let line = LinePath::new(Vector3::zeros(), Vector3::new(0.0, 0.0, 10.0));
    let t0 = line.tangent(0.0);
    let t1 = line.tangent(0.5);
    assert_relative_eq!(t0, t1, epsilon = 1e-6);
    assert_relative_eq!(t0.norm(), 1.0, epsilon = 1e-6);
}

#[test]
fn helix_path_start_on_circle() {
    let helix = HelixPath::new(10.0, 5.0, 3);
    let start = helix.point(0.0);
    // At t=0, helix starts at (radius, 0, 0)
    assert_relative_eq!(start.x, 10.0, epsilon = 1e-6);
    assert_relative_eq!(start.y, 0.0, epsilon = 1e-6);
    assert_relative_eq!(start.z, 0.0, epsilon = 1e-6);
}

#[test]
fn helix_path_rises_linearly() {
    let helix = HelixPath::new(10.0, 5.0, 2);
    let end = helix.point(1.0);
    // Total height = pitch * turns = 5 * 2 = 10
    assert_relative_eq!(end.z, 10.0, epsilon = 1e-6);
}

#[test]
fn spiral_path_radius_decreases() {
    let spiral = SpiralPath::new(
        |t| 20.0 * (1.0 - t),  // radius decreases from 20 to 0
        |t| 50.0 * t,          // height increases from 0 to 50
        3,
    );
    let start = spiral.point(0.0);
    let end = spiral.point(1.0);
    assert!(start.x.abs() > end.x.abs() + end.y.abs());
}
```

**Step 2: Run tests to verify they fail**

Run: `cargo test -p monad-sdf --test path_test`
Expected: FAIL.

**Step 3: Implement path abstractions**

```rust
// crates/monad-sdf/src/path.rs
use nalgebra::Vector3;
use std::f64::consts::PI;

/// A parametric path P(t) where t in [0, 1].
pub trait Path: Send + Sync {
    /// Position at parameter t.
    fn point(&self, t: f64) -> Vector3<f64>;

    /// Unit tangent at parameter t.
    fn tangent(&self, t: f64) -> Vector3<f64> {
        let eps = 1e-6;
        let t0 = (t - eps).max(0.0);
        let t1 = (t + eps).min(1.0);
        let dir = self.point(t1) - self.point(t0);
        let len = dir.norm();
        if len > 1e-10 { dir / len } else { Vector3::new(0.0, 0.0, 1.0) }
    }
}

/// Straight line from start to end.
pub struct LinePath {
    pub start: Vector3<f64>,
    pub end: Vector3<f64>,
}

impl LinePath {
    pub fn new(start: Vector3<f64>, end: Vector3<f64>) -> Self {
        Self { start, end }
    }
}

impl Path for LinePath {
    fn point(&self, t: f64) -> Vector3<f64> {
        self.start + (self.end - self.start) * t
    }

    fn tangent(&self, _t: f64) -> Vector3<f64> {
        let dir = self.end - self.start;
        let len = dir.norm();
        if len > 1e-10 { dir / len } else { Vector3::new(0.0, 0.0, 1.0) }
    }
}

/// Helix with constant radius, pitch, and number of turns.
/// The eigenform of Order 2 (constant curvature and torsion).
pub struct HelixPath {
    pub radius: f64,
    pub pitch: f64,
    pub turns: usize,
}

impl HelixPath {
    pub fn new(radius: f64, pitch: f64, turns: usize) -> Self {
        Self { radius, pitch, turns }
    }
}

impl Path for HelixPath {
    fn point(&self, t: f64) -> Vector3<f64> {
        let angle = t * 2.0 * PI * self.turns as f64;
        let height = t * self.pitch * self.turns as f64;
        Vector3::new(
            self.radius * angle.cos(),
            self.radius * angle.sin(),
            height,
        )
    }
}

/// Spiral with variable radius and height, parameterized by closures.
/// Used for Order 3 eigenform (horn/tusk) paths.
pub struct SpiralPath {
    radius_fn: Box<dyn Fn(f64) -> f64 + Send + Sync>,
    height_fn: Box<dyn Fn(f64) -> f64 + Send + Sync>,
    turns: usize,
}

impl SpiralPath {
    pub fn new(
        radius_fn: impl Fn(f64) -> f64 + Send + Sync + 'static,
        height_fn: impl Fn(f64) -> f64 + Send + Sync + 'static,
        turns: usize,
    ) -> Self {
        Self {
            radius_fn: Box::new(radius_fn),
            height_fn: Box::new(height_fn),
            turns,
        }
    }
}

impl Path for SpiralPath {
    fn point(&self, t: f64) -> Vector3<f64> {
        let angle = t * 2.0 * PI * self.turns as f64;
        let r = (self.radius_fn)(t);
        let h = (self.height_fn)(t);
        Vector3::new(r * angle.cos(), r * angle.sin(), h)
    }
}
```

Update `lib.rs`:
```rust
pub mod primitives;
pub mod csg;
pub mod shape;
pub mod mesh;
pub mod path;
```

**Step 4: Run tests**

Run: `cargo test -p monad-sdf --test path_test`
Expected: All 6 tests PASS.

**Step 5: Commit**

```bash
git add crates/monad-sdf/
git commit -m "feat: add path abstractions — LinePath, HelixPath, SpiralPath"
```

---

## Task 7: Transport — Orders 0-2 (Primitive, Rigid, Frame)

**Files:**
- Create: `crates/monad-sdf/src/transport.rs`
- Create: `crates/monad-sdf/src/frame.rs`
- Create: `crates/monad-sdf/tests/transport_test.rs`
- Modify: `crates/monad-sdf/src/lib.rs`

This is the core of the Orders of Morphology prover.

**Step 1: Write failing tests**

```rust
// crates/monad-sdf/tests/transport_test.rs
use approx::assert_relative_eq;
use nalgebra::Vector3;
use monad_sdf::shape::{Sdf, Sphere};
use monad_sdf::path::{LinePath, HelixPath};
use monad_sdf::transport::{order0, order1, order2, TransportShape};
use monad_sdf::mesh::extract_mesh;

#[test]
fn order0_is_just_the_section() {
    // Order 0: S = C(s) — shape IS the cross-section
    let section = Sphere::new(Vector3::zeros(), 5.0);
    let shape = order0(section);
    assert_relative_eq!(shape.evaluate(Vector3::zeros()), -5.0, epsilon = 1e-6);
    assert_relative_eq!(shape.evaluate(Vector3::new(5.0, 0.0, 0.0)), 0.0, epsilon = 1e-6);
}

#[test]
fn order1_cone_eigenform() {
    // Order 1 eigenform: Cone — linear scaling along path
    // Circle swept along Z-axis with scale tapering from 1.0 to 0.0
    let path = LinePath::new(Vector3::zeros(), Vector3::new(0.0, 0.0, 20.0));
    let section_radius = 10.0;
    let scale_fn = |t: f64| 1.0 - t;  // Taper to point

    let shape = order1(path, section_radius, scale_fn, 128);

    // At base (z=0), radius should be ~10
    let base_edge = shape.evaluate(Vector3::new(10.0, 0.0, 0.0));
    assert!(base_edge.abs() < 1.0, "Base edge should be near surface, got {base_edge}");

    // At tip (z=20), radius should be ~0 — point should be outside
    let tip = shape.evaluate(Vector3::new(5.0, 0.0, 20.0));
    assert!(tip > 0.0, "Should be outside at tip, got {tip}");

    // Can extract mesh
    let mesh = extract_mesh(
        &shape,
        Vector3::new(-12.0, -12.0, -1.0),
        Vector3::new(12.0, 12.0, 21.0),
        64,
    );
    assert!(mesh.vertices.len() > 50, "Cone mesh should have vertices");
}

#[test]
fn order2_helix_eigenform() {
    // Order 2 eigenform: Helix — circular section swept along helix path
    let path = HelixPath::new(15.0, 8.0, 3);
    let section_radius = 2.0;

    let shape = order2(path, section_radius, 128);

    // Point on helix path should be inside (negative SDF)
    let on_path = Vector3::new(15.0, 0.0, 0.0); // t=0 start of helix
    let d = shape.evaluate(on_path);
    assert!(d < 0.0, "Point on path should be inside, got {d}");

    // Point far from helix should be outside
    let far = shape.evaluate(Vector3::new(0.0, 0.0, 0.0));
    assert!(far > 0.0, "Point at origin should be outside helix, got {far}");

    let mesh = extract_mesh(
        &shape,
        Vector3::new(-20.0, -20.0, -2.0),
        Vector3::new(20.0, 20.0, 26.0),
        64,
    );
    assert!(mesh.vertices.len() > 100, "Helix mesh should have many vertices");
}
```

**Step 2: Run tests to verify they fail**

Run: `cargo test -p monad-sdf --test transport_test`
Expected: FAIL.

**Step 3: Implement frame computation**

```rust
// crates/monad-sdf/src/frame.rs
use nalgebra::{Matrix3, Vector3};

/// A local coordinate frame at a point on a path.
/// The tangent (T), normal (N), and binormal (B) vectors.
pub struct FrenetFrame {
    pub tangent: Vector3<f64>,
    pub normal: Vector3<f64>,
    pub binormal: Vector3<f64>,
}

impl FrenetFrame {
    /// Compute a robust frame for a tangent direction.
    /// Uses an arbitrary perpendicular for the normal if curvature is zero.
    pub fn from_tangent(tangent: Vector3<f64>) -> Self {
        let t = tangent.normalize();

        // Find a vector not parallel to tangent
        let arbitrary = if t.x.abs() < 0.9 {
            Vector3::new(1.0, 0.0, 0.0)
        } else {
            Vector3::new(0.0, 1.0, 0.0)
        };

        let normal = t.cross(&arbitrary).normalize();
        let binormal = t.cross(&normal).normalize();

        Self { tangent: t, normal, binormal }
    }

    /// Build a rotation matrix that maps local frame to world frame.
    /// Local X -> normal, local Y -> binormal, local Z -> tangent.
    pub fn to_matrix(&self) -> Matrix3<f64> {
        Matrix3::from_columns(&[self.normal, self.binormal, self.tangent])
    }
}
```

**Step 4: Implement transport operations**

```rust
// crates/monad-sdf/src/transport.rs
use nalgebra::Vector3;
use crate::shape::Sdf;
use crate::path::Path;
use crate::frame::FrenetFrame;

/// Order 0: S = C(s). Shape IS the cross-section. No transport.
pub fn order0<S: Sdf + 'static>(section: S) -> TransportShape {
    TransportShape {
        eval: Box::new(move |point| section.evaluate(point)),
    }
}

/// Order 1: Rigid transport with scaling.
/// Circle of `section_radius` swept along path with `scale_fn(t)` applied uniformly.
/// Produces cones (scale linear), cylinders (scale constant), etc.
pub fn order1<P: Path + 'static>(
    path: P,
    section_radius: f64,
    scale_fn: impl Fn(f64) -> f64 + Send + Sync + 'static,
    samples: usize,
) -> TransportShape {
    TransportShape {
        eval: Box::new(move |point| {
            let mut min_dist = f64::MAX;

            for i in 0..=samples {
                let t = i as f64 / samples as f64;
                let path_point = path.point(t);
                let scale = scale_fn(t);

                if scale <= 0.0 {
                    continue;
                }

                let offset = point - path_point;
                let tangent = path.tangent(t);
                let frame = FrenetFrame::from_tangent(tangent);

                // Project offset onto the frame's cross-section plane
                let local_x = offset.dot(&frame.normal);
                let local_y = offset.dot(&frame.binormal);
                let local_z = offset.dot(&frame.tangent);

                // Distance in the cross-section plane, scaled
                let radial = (local_x * local_x + local_y * local_y).sqrt();
                let d = radial / scale - section_radius;

                // Blend with axial distance for smooth result
                let half_step = 0.5 / samples as f64;
                let path_len = (path.point(1.0) - path.point(0.0)).norm();
                let axial_extent = half_step * path_len;

                let capped = if local_z.abs() > axial_extent {
                    let axial_d = local_z.abs() - axial_extent;
                    if d > 0.0 {
                        (d * d + axial_d * axial_d).sqrt()
                    } else {
                        d.max(axial_d)
                    }
                } else {
                    d
                };

                min_dist = min_dist.min(capped);
            }

            min_dist
        }),
    }
}

/// Order 2: Frame transport.
/// Circle of `section_radius` swept along path with Frenet frame following curvature.
/// The section is rigid — only the frame rotates.
pub fn order2<P: Path + 'static>(
    path: P,
    section_radius: f64,
    samples: usize,
) -> TransportShape {
    // Order 2 is Order 1 with scale = 1.0 (section unchanged)
    // but the frame transport follows the path's curvature naturally.
    // The implementation is identical to order1 with constant scale,
    // because FrenetFrame already derives from the tangent.
    order1(path, section_radius, |_| 1.0, samples)
}

/// The output of a transport operation: a shape you can evaluate.
pub struct TransportShape {
    eval: Box<dyn Fn(Vector3<f64>) -> f64 + Send + Sync>,
}

impl Sdf for TransportShape {
    fn evaluate(&self, point: Vector3<f64>) -> f64 {
        (self.eval)(point)
    }
}
```

Update `lib.rs`:
```rust
pub mod primitives;
pub mod csg;
pub mod shape;
pub mod mesh;
pub mod path;
pub mod frame;
pub mod transport;
```

**Step 5: Run tests**

Run: `cargo test -p monad-sdf --test transport_test`
Expected: All 3 tests PASS. (The Order 1 cone and Order 2 helix tests may need tolerance adjustments — the SDF from sampled transport is approximate.)

**Step 6: Commit**

```bash
git add crates/monad-sdf/
git commit -m "feat: add transport Orders 0-2 — primitive, cone eigenform, helix eigenform"
```

---

## Task 8: Transport — Order 3 (Section Evolution, Horn Eigenform)

**Files:**
- Modify: `crates/monad-sdf/src/transport.rs`
- Modify: `crates/monad-sdf/tests/transport_test.rs`

**Step 1: Add failing test for Order 3**

Append to `tests/transport_test.rs`:

```rust
use monad_sdf::path::SpiralPath;
use monad_sdf::transport::order3;

#[test]
fn order3_horn_eigenform() {
    // Order 3 eigenform: Horn — section tapers and rotates along a spiral path
    let path = SpiralPath::new(
        |t| 20.0 * (1.0 - t * 0.8),  // Radius decreases
        |t| 50.0 * t,                  // Height increases
        2,
    );
    let section_radius = 8.0;
    let scale_fn = |t: f64| 1.0 - 0.9 * t;    // Taper to near-point
    let twist_fn = |t: f64| t * std::f64::consts::PI;  // Half-turn twist

    let shape = order3(path, section_radius, scale_fn, twist_fn, 200);

    // Base of horn should be wide and inside
    let base = shape.evaluate(Vector3::new(20.0, 0.0, 0.0));
    assert!(base < 0.0, "Base of horn should be inside, got {base}");

    // Tip should be narrow — point away from path should be outside
    let near_tip = shape.evaluate(Vector3::new(10.0, 0.0, 45.0));
    assert!(near_tip > 0.0, "Near tip but offset should be outside, got {near_tip}");

    // Should produce a mesh
    let mesh = extract_mesh(
        &shape,
        Vector3::new(-30.0, -30.0, -5.0),
        Vector3::new(30.0, 30.0, 55.0),
        64,
    );
    assert!(mesh.vertices.len() > 100, "Horn mesh should have many vertices");
}
```

**Step 2: Run test to verify it fails**

Run: `cargo test -p monad-sdf --test transport_test -- order3`
Expected: FAIL.

**Step 3: Implement Order 3 transport**

Add to `transport.rs`:

```rust
/// Order 3: Section evolution (morph transport).
/// The cross-section can change scale and twist along the path.
/// `scale_fn(t)` controls taper, `twist_fn(t)` controls rotation about the path tangent.
/// The horn is the eigenform: monotonic taper + smooth twist along a spiral.
pub fn order3<P: Path + 'static>(
    path: P,
    section_radius: f64,
    scale_fn: impl Fn(f64) -> f64 + Send + Sync + 'static,
    twist_fn: impl Fn(f64) -> f64 + Send + Sync + 'static,
    samples: usize,
) -> TransportShape {
    TransportShape {
        eval: Box::new(move |point| {
            let mut min_dist = f64::MAX;

            for i in 0..=samples {
                let t = i as f64 / samples as f64;
                let path_point = path.point(t);
                let scale = scale_fn(t);
                let twist = twist_fn(t);

                if scale <= 0.0 {
                    continue;
                }

                let offset = point - path_point;
                let tangent = path.tangent(t);
                let frame = FrenetFrame::from_tangent(tangent);

                // Project onto cross-section plane
                let local_x = offset.dot(&frame.normal);
                let local_y = offset.dot(&frame.binormal);
                let local_z = offset.dot(&frame.tangent);

                // Apply twist: rotate the local 2D coordinates
                let cos_tw = twist.cos();
                let sin_tw = twist.sin();
                let twisted_x = local_x * cos_tw - local_y * sin_tw;
                let twisted_y = local_x * sin_tw + local_y * cos_tw;

                // Evaluate scaled section distance
                let radial = (twisted_x * twisted_x + twisted_y * twisted_y).sqrt();
                let d = radial / scale - section_radius;

                // Blend with axial distance
                let half_step = 0.5 / samples as f64;
                let path_len = {
                    let t0 = ((i as f64 - 0.5) / samples as f64).max(0.0);
                    let t1 = ((i as f64 + 0.5) / samples as f64).min(1.0);
                    (path.point(t1) - path.point(t0)).norm()
                };
                let axial_extent = path_len * 0.5;

                let capped = if local_z.abs() > axial_extent {
                    let axial_d = local_z.abs() - axial_extent;
                    if d > 0.0 {
                        (d * d + axial_d * axial_d).sqrt()
                    } else {
                        d.max(axial_d)
                    }
                } else {
                    d
                };

                min_dist = min_dist.min(capped);
            }

            min_dist
        }),
    }
}
```

**Step 4: Run tests**

Run: `cargo test -p monad-sdf --test transport_test`
Expected: All 4 tests PASS.

**Step 5: Commit**

```bash
git add crates/monad-sdf/
git commit -m "feat: add transport Order 3 — section evolution, horn eigenform"
```

---

## Task 9: STL Export

**Files:**
- Create: `crates/monad-sdf/src/export.rs`
- Create: `crates/monad-sdf/tests/export_test.rs`
- Modify: `crates/monad-sdf/src/lib.rs`

**Step 1: Write failing test**

```rust
// crates/monad-sdf/tests/export_test.rs
use nalgebra::Vector3;
use monad_sdf::shape::Sphere;
use monad_sdf::mesh::extract_mesh;
use monad_sdf::export::write_stl;
use std::path::PathBuf;

#[test]
fn write_stl_produces_valid_file() {
    let sphere = Sphere::new(Vector3::zeros(), 5.0);
    let mesh = extract_mesh(
        &sphere,
        Vector3::new(-6.0, -6.0, -6.0),
        Vector3::new(6.0, 6.0, 6.0),
        32,
    );

    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("test_sphere.stl");
    write_stl(&mesh, &path).unwrap();

    // STL binary format: 80 byte header + 4 byte triangle count + 50 bytes per triangle
    let metadata = std::fs::metadata(&path).unwrap();
    let expected_tris = mesh.indices.len() / 3;
    let expected_size = 80 + 4 + expected_tris * 50;
    assert_eq!(metadata.len() as usize, expected_size);

    std::fs::remove_file(&path).ok();
}
```

**Step 2: Run test to verify it fails**

Run: `cargo test -p monad-sdf --test export_test`
Expected: FAIL.

**Step 3: Implement STL export**

```rust
// crates/monad-sdf/src/export.rs
use crate::mesh::TriangleMesh;
use std::io::Write;
use std::path::Path;

/// Write a binary STL file from a triangle mesh.
pub fn write_stl(mesh: &TriangleMesh, path: &Path) -> std::io::Result<()> {
    let mut file = std::fs::File::create(path)?;

    // 80-byte header
    let header = [0u8; 80];
    file.write_all(&header)?;

    // Triangle count
    let tri_count = (mesh.indices.len() / 3) as u32;
    file.write_all(&tri_count.to_le_bytes())?;

    // Triangles
    for chunk in mesh.indices.chunks(3) {
        let (a, b, c) = (chunk[0] as usize, chunk[1] as usize, chunk[2] as usize);
        let va = &mesh.vertices[a];
        let vb = &mesh.vertices[b];
        let vc = &mesh.vertices[c];

        // Face normal
        let e1 = vb - va;
        let e2 = vc - va;
        let normal = e1.cross(&e2).normalize();

        // Normal (3 floats)
        file.write_all(&(normal.x as f32).to_le_bytes())?;
        file.write_all(&(normal.y as f32).to_le_bytes())?;
        file.write_all(&(normal.z as f32).to_le_bytes())?;

        // Vertex A
        file.write_all(&(va.x as f32).to_le_bytes())?;
        file.write_all(&(va.y as f32).to_le_bytes())?;
        file.write_all(&(va.z as f32).to_le_bytes())?;

        // Vertex B
        file.write_all(&(vb.x as f32).to_le_bytes())?;
        file.write_all(&(vb.y as f32).to_le_bytes())?;
        file.write_all(&(vb.z as f32).to_le_bytes())?;

        // Vertex C
        file.write_all(&(vc.x as f32).to_le_bytes())?;
        file.write_all(&(vc.y as f32).to_le_bytes())?;
        file.write_all(&(vc.z as f32).to_le_bytes())?;

        // Attribute byte count (unused)
        file.write_all(&0u16.to_le_bytes())?;
    }

    Ok(())
}
```

Update `lib.rs`:
```rust
pub mod primitives;
pub mod csg;
pub mod shape;
pub mod mesh;
pub mod path;
pub mod frame;
pub mod transport;
pub mod export;
```

**Step 4: Run tests**

Run: `cargo test -p monad-sdf --test export_test`
Expected: PASS.

**Step 5: Commit**

```bash
git add crates/monad-sdf/
git commit -m "feat: add binary STL export"
```

---

## Task 10: Axum WebSocket Server — Mesh Streaming

**Files:**
- Modify: `crates/monad-server/src/main.rs`
- Create: `crates/monad-server/src/ws.rs`
- Create: `crates/monad-server/src/eigenforms.rs`

**Step 1: Implement eigenform generators**

```rust
// crates/monad-server/src/eigenforms.rs
use monad_sdf::shape::{Sdf, Sphere};
use monad_sdf::path::{LinePath, HelixPath, SpiralPath};
use monad_sdf::transport::{order0, order1, order2, order3, TransportShape};
use monad_sdf::mesh::{extract_mesh, TriangleMesh};
use nalgebra::Vector3;

pub struct EigenformResult {
    pub name: String,
    pub order: u8,
    pub mesh: TriangleMesh,
}

pub fn generate_eigenform(order: u8) -> EigenformResult {
    match order {
        0 => {
            let shape = order0(Sphere::new(Vector3::zeros(), 10.0));
            let mesh = extract_mesh(
                &shape,
                Vector3::new(-12.0, -12.0, -12.0),
                Vector3::new(12.0, 12.0, 12.0),
                64,
            );
            EigenformResult { name: "Sphere (Order 0)".into(), order: 0, mesh }
        }
        1 => {
            let path = LinePath::new(Vector3::zeros(), Vector3::new(0.0, 0.0, 30.0));
            let shape = order1(path, 12.0, |t| 1.0 - t, 128);
            let mesh = extract_mesh(
                &shape,
                Vector3::new(-14.0, -14.0, -2.0),
                Vector3::new(14.0, 14.0, 32.0),
                64,
            );
            EigenformResult { name: "Cone (Order 1)".into(), order: 1, mesh }
        }
        2 => {
            let path = HelixPath::new(15.0, 8.0, 3);
            let shape = order2(path, 2.5, 256);
            let mesh = extract_mesh(
                &shape,
                Vector3::new(-20.0, -20.0, -4.0),
                Vector3::new(20.0, 20.0, 28.0),
                64,
            );
            EigenformResult { name: "Helix (Order 2)".into(), order: 2, mesh }
        }
        3 => {
            let path = SpiralPath::new(
                |t| 20.0 * (1.0 - t * 0.7),
                |t| 40.0 * t,
                2,
            );
            let shape = order3(path, 7.0, |t| 1.0 - 0.85 * t, |t| t * std::f64::consts::PI, 256);
            let mesh = extract_mesh(
                &shape,
                Vector3::new(-25.0, -25.0, -5.0),
                Vector3::new(25.0, 25.0, 45.0),
                64,
            );
            EigenformResult { name: "Horn (Order 3)".into(), order: 3, mesh }
        }
        _ => {
            // Fallback: sphere
            let shape = order0(Sphere::new(Vector3::zeros(), 5.0));
            let mesh = extract_mesh(
                &shape,
                Vector3::new(-6.0, -6.0, -6.0),
                Vector3::new(6.0, 6.0, 6.0),
                32,
            );
            EigenformResult { name: "Unknown".into(), order, mesh }
        }
    }
}
```

**Step 2: Implement WebSocket handler**

```rust
// crates/monad-server/src/ws.rs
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
                if let Ok(cmd) = serde_json::from_str::<WsCommand>(&text) {
                    match cmd.action.as_str() {
                        "eigenform" => {
                            let order = cmd.order.unwrap_or(0);
                            // Run mesh generation on blocking thread (CPU-intensive)
                            let result = tokio::task::spawn_blocking(move || {
                                generate_eigenform(order)
                            })
                            .await
                            .unwrap();

                            // Send mesh as binary
                            let binary = result.mesh.to_binary();
                            if socket.send(Message::Binary(binary.into())).await.is_err() {
                                break;
                            }

                            // Send metadata as text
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
```

**Step 3: Wire up the Axum server**

```rust
// crates/monad-server/src/main.rs
mod ws;
mod eigenforms;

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

**Step 4: Test manually**

Run: `cargo run -p monad-server`
Expected: "Monad server listening on 0.0.0.0:3001"

Test with curl: `curl http://localhost:3001/health`
Expected: "ok"

**Step 5: Commit**

```bash
git add crates/monad-server/
git commit -m "feat: add Axum WebSocket server with eigenform mesh streaming"
```

---

## Task 11: React + Three.js Frontend — Eigenform Viewer

**Files:**
- Create: `frontend/package.json`
- Create: `frontend/vite.config.ts`
- Create: `frontend/tsconfig.json`
- Create: `frontend/index.html`
- Create: `frontend/src/main.tsx`
- Create: `frontend/src/App.tsx`
- Create: `frontend/src/viewport/Viewport.tsx`
- Create: `frontend/src/viewport/useMeshWebSocket.ts`

**Step 1: Initialize frontend project**

Run:
```bash
cd /c/Users/charl/Monad
npm create vite@latest frontend -- --template react-ts
cd frontend
npm install three @types/three
npm install
```

**Step 2: Create mesh WebSocket hook**

```typescript
// frontend/src/viewport/useMeshWebSocket.ts
import { useState, useCallback, useRef, useEffect } from 'react';
import * as THREE from 'three';

interface MeshMetadata {
  name: string;
  order: number;
  vertices: number;
  triangles: number;
}

export function useMeshWebSocket(url: string) {
  const [geometry, setGeometry] = useState<THREE.BufferGeometry | null>(null);
  const [metadata, setMetadata] = useState<MeshMetadata | null>(null);
  const [connected, setConnected] = useState(false);
  const wsRef = useRef<WebSocket | null>(null);

  useEffect(() => {
    const ws = new WebSocket(url);
    ws.binaryType = 'arraybuffer';
    wsRef.current = ws;

    ws.onopen = () => setConnected(true);
    ws.onclose = () => setConnected(false);

    ws.onmessage = (event) => {
      if (event.data instanceof ArrayBuffer) {
        // Binary message: mesh data
        const view = new DataView(event.data);
        let offset = 0;

        // Read vertex count
        const vertexCount = view.getUint32(offset, true);
        offset += 4;

        // Read vertices (f32 * 3 * vertexCount)
        const positions = new Float32Array(vertexCount * 3);
        for (let i = 0; i < vertexCount * 3; i++) {
          positions[i] = view.getFloat32(offset, true);
          offset += 4;
        }

        // Read normals (f32 * 3 * vertexCount)
        const normals = new Float32Array(vertexCount * 3);
        for (let i = 0; i < vertexCount * 3; i++) {
          normals[i] = view.getFloat32(offset, true);
          offset += 4;
        }

        // Read index count
        const indexCount = view.getUint32(offset, true);
        offset += 4;

        // Read indices (u32 * indexCount)
        const indices = new Uint32Array(indexCount);
        for (let i = 0; i < indexCount; i++) {
          indices[i] = view.getUint32(offset, true);
          offset += 4;
        }

        // Build Three.js geometry
        const geo = new THREE.BufferGeometry();
        geo.setAttribute('position', new THREE.BufferAttribute(positions, 3));
        geo.setAttribute('normal', new THREE.BufferAttribute(normals, 3));
        geo.setIndex(new THREE.BufferAttribute(indices, 1));

        setGeometry(geo);
      } else if (typeof event.data === 'string') {
        // Text message: metadata
        try {
          setMetadata(JSON.parse(event.data));
        } catch {}
      }
    };

    return () => ws.close();
  }, [url]);

  const requestEigenform = useCallback((order: number) => {
    if (wsRef.current?.readyState === WebSocket.OPEN) {
      wsRef.current.send(JSON.stringify({ action: 'eigenform', order }));
    }
  }, []);

  return { geometry, metadata, connected, requestEigenform };
}
```

**Step 3: Create 3D viewport component**

```tsx
// frontend/src/viewport/Viewport.tsx
import { useRef, useEffect } from 'react';
import * as THREE from 'three';

interface ViewportProps {
  geometry: THREE.BufferGeometry | null;
}

export function Viewport({ geometry }: ViewportProps) {
  const containerRef = useRef<HTMLDivElement>(null);
  const rendererRef = useRef<THREE.WebGLRenderer | null>(null);
  const sceneRef = useRef<THREE.Scene | null>(null);
  const cameraRef = useRef<THREE.PerspectiveCamera | null>(null);
  const meshRef = useRef<THREE.Mesh | null>(null);

  // Initialize Three.js scene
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
    camera.lookAt(0, 10, 0);
    cameraRef.current = camera;

    const renderer = new THREE.WebGLRenderer({ antialias: true });
    renderer.setSize(containerRef.current.clientWidth, containerRef.current.clientHeight);
    renderer.setPixelRatio(window.devicePixelRatio);
    containerRef.current.appendChild(renderer.domElement);
    rendererRef.current = renderer;

    // Lighting
    const ambient = new THREE.AmbientLight(0x404060, 0.5);
    scene.add(ambient);
    const directional = new THREE.DirectionalLight(0xffffff, 1.0);
    directional.position.set(50, 50, 50);
    scene.add(directional);
    const fill = new THREE.DirectionalLight(0x8888ff, 0.3);
    fill.position.set(-30, -10, -30);
    scene.add(fill);

    // Grid helper
    const grid = new THREE.GridHelper(100, 20, 0x333355, 0x222244);
    scene.add(grid);

    // Orbit-like mouse control (simple rotation)
    let isDragging = false;
    let prevX = 0, prevY = 0;
    let rotX = 0.5, rotY = 0.3;
    const radius = 60;

    const updateCamera = () => {
      camera.position.x = radius * Math.sin(rotX) * Math.cos(rotY);
      camera.position.y = radius * Math.sin(rotY) + 10;
      camera.position.z = radius * Math.cos(rotX) * Math.cos(rotY);
      camera.lookAt(0, 10, 0);
    };
    updateCamera();

    const onMouseDown = (e: MouseEvent) => { isDragging = true; prevX = e.clientX; prevY = e.clientY; };
    const onMouseUp = () => { isDragging = false; };
    const onMouseMove = (e: MouseEvent) => {
      if (!isDragging) return;
      rotX += (e.clientX - prevX) * 0.01;
      rotY += (e.clientY - prevY) * 0.01;
      rotY = Math.max(-1.2, Math.min(1.2, rotY));
      prevX = e.clientX;
      prevY = e.clientY;
      updateCamera();
    };

    renderer.domElement.addEventListener('mousedown', onMouseDown);
    window.addEventListener('mouseup', onMouseUp);
    window.addEventListener('mousemove', onMouseMove);

    // Render loop
    let animId: number;
    const animate = () => {
      animId = requestAnimationFrame(animate);
      renderer.render(scene, camera);
    };
    animate();

    // Resize
    const onResize = () => {
      if (!containerRef.current) return;
      camera.aspect = containerRef.current.clientWidth / containerRef.current.clientHeight;
      camera.updateProjectionMatrix();
      renderer.setSize(containerRef.current.clientWidth, containerRef.current.clientHeight);
    };
    window.addEventListener('resize', onResize);

    return () => {
      cancelAnimationFrame(animId);
      renderer.dispose();
      renderer.domElement.remove();
      window.removeEventListener('resize', onResize);
      window.removeEventListener('mouseup', onMouseUp);
      window.removeEventListener('mousemove', onMouseMove);
    };
  }, []);

  // Update mesh when geometry changes
  useEffect(() => {
    if (!sceneRef.current || !geometry) return;

    // Remove old mesh
    if (meshRef.current) {
      sceneRef.current.remove(meshRef.current);
      meshRef.current.geometry.dispose();
    }

    const material = new THREE.MeshStandardMaterial({
      color: 0x4a9eff,
      metalness: 0.3,
      roughness: 0.6,
      side: THREE.DoubleSide,
    });

    const mesh = new THREE.Mesh(geometry, material);
    sceneRef.current.add(mesh);
    meshRef.current = mesh;
  }, [geometry]);

  return <div ref={containerRef} style={{ width: '100%', height: '100%' }} />;
}
```

**Step 4: Create App with eigenform selector**

```tsx
// frontend/src/App.tsx
import { Viewport } from './viewport/Viewport';
import { useMeshWebSocket } from './viewport/useMeshWebSocket';

function App() {
  const { geometry, metadata, connected, requestEigenform } =
    useMeshWebSocket('ws://localhost:3001/ws');

  return (
    <div style={{ display: 'flex', flexDirection: 'column', height: '100vh', background: '#0a0a1a', color: '#e0e0e0', fontFamily: 'monospace' }}>
      {/* Header */}
      <div style={{ padding: '12px 20px', borderBottom: '1px solid #333', display: 'flex', alignItems: 'center', gap: '20px' }}>
        <h1 style={{ margin: 0, fontSize: '18px', letterSpacing: '2px' }}>MONAD</h1>
        <span style={{ fontSize: '12px', color: connected ? '#4a9' : '#a44' }}>
          {connected ? 'Connected' : 'Disconnected'}
        </span>
        {metadata && (
          <span style={{ fontSize: '12px', color: '#888' }}>
            {metadata.name} | {metadata.vertices} vertices | {metadata.triangles} triangles
          </span>
        )}
      </div>

      {/* Main area */}
      <div style={{ flex: 1, display: 'flex' }}>
        {/* Sidebar: Order selector */}
        <div style={{ width: '200px', padding: '16px', borderRight: '1px solid #333' }}>
          <h3 style={{ margin: '0 0 12px', fontSize: '13px', color: '#888' }}>EIGENFORMS</h3>
          {[
            { order: 0, name: 'Sphere', label: 'Order 0 — Primitive' },
            { order: 1, name: 'Cone', label: 'Order 1 — Rigid Transport' },
            { order: 2, name: 'Helix', label: 'Order 2 — Frame Transport' },
            { order: 3, name: 'Horn', label: 'Order 3 — Section Evolution' },
          ].map(({ order, name, label }) => (
            <button
              key={order}
              onClick={() => requestEigenform(order)}
              style={{
                display: 'block',
                width: '100%',
                padding: '10px',
                marginBottom: '8px',
                background: metadata?.order === order ? '#1a3a5c' : '#1a1a2e',
                border: `1px solid ${metadata?.order === order ? '#4a9eff' : '#333'}`,
                color: '#e0e0e0',
                cursor: 'pointer',
                textAlign: 'left',
                borderRadius: '4px',
                fontFamily: 'monospace',
                fontSize: '12px',
              }}
            >
              <strong>{name}</strong>
              <br />
              <span style={{ color: '#888', fontSize: '10px' }}>{label}</span>
            </button>
          ))}
        </div>

        {/* 3D Viewport */}
        <div style={{ flex: 1 }}>
          <Viewport geometry={geometry} />
        </div>
      </div>
    </div>
  );
}

export default App;
```

**Step 5: Update index.html and main.tsx**

```html
<!-- frontend/index.html -->
<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>Monad CAD</title>
  <style>
    * { margin: 0; padding: 0; box-sizing: border-box; }
    html, body, #root { width: 100%; height: 100%; overflow: hidden; }
  </style>
</head>
<body>
  <div id="root"></div>
  <script type="module" src="/src/main.tsx"></script>
</body>
</html>
```

```tsx
// frontend/src/main.tsx
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import App from './App';

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
```

**Step 6: Test end-to-end**

Terminal 1: `cd /c/Users/charl/Monad && cargo run -p monad-server`
Terminal 2: `cd /c/Users/charl/Monad/frontend && npm run dev`

Open browser to `http://localhost:5173`. Click "Cone" — should see a cone rendered in the 3D viewport.

**Step 7: Commit**

```bash
git add frontend/
git commit -m "feat: add React + Three.js frontend with eigenform viewer"
```

---

## Task 12: Integration Test — Eigenform Gallery

**Files:**
- Create: `crates/monad-sdf/tests/eigenforms_test.rs`
- Create: `crates/monad-sdf/tests/stl_output/` (output directory)

**Step 1: Write integration test that generates all eigenforms and exports STL**

```rust
// crates/monad-sdf/tests/eigenforms_test.rs
use nalgebra::Vector3;
use monad_sdf::shape::{Sdf, Sphere};
use monad_sdf::path::{LinePath, HelixPath, SpiralPath};
use monad_sdf::transport::{order0, order1, order2, order3};
use monad_sdf::mesh::extract_mesh;
use monad_sdf::export::write_stl;
use std::path::PathBuf;

fn output_dir() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("eigenforms");
    std::fs::create_dir_all(&dir).ok();
    dir
}

#[test]
fn eigenform_order0_sphere() {
    let shape = order0(Sphere::new(Vector3::zeros(), 10.0));
    let mesh = extract_mesh(&shape, Vector3::from_element(-12.0), Vector3::from_element(12.0), 64);
    assert!(mesh.indices.len() / 3 > 100);
    write_stl(&mesh, &output_dir().join("order0_sphere.stl")).unwrap();
}

#[test]
fn eigenform_order1_cone() {
    let path = LinePath::new(Vector3::zeros(), Vector3::new(0.0, 0.0, 30.0));
    let shape = order1(path, 12.0, |t| 1.0 - t, 128);
    let mesh = extract_mesh(
        &shape,
        Vector3::new(-14.0, -14.0, -2.0),
        Vector3::new(14.0, 14.0, 32.0),
        64,
    );
    assert!(mesh.indices.len() / 3 > 100, "Cone should have >100 triangles");
    write_stl(&mesh, &output_dir().join("order1_cone.stl")).unwrap();
}

#[test]
fn eigenform_order2_helix() {
    let path = HelixPath::new(15.0, 8.0, 3);
    let shape = order2(path, 2.5, 256);
    let mesh = extract_mesh(
        &shape,
        Vector3::new(-20.0, -20.0, -4.0),
        Vector3::new(20.0, 20.0, 28.0),
        64,
    );
    assert!(mesh.indices.len() / 3 > 200, "Helix should have >200 triangles");
    write_stl(&mesh, &output_dir().join("order2_helix.stl")).unwrap();
}

#[test]
fn eigenform_order3_horn() {
    let path = SpiralPath::new(
        |t| 20.0 * (1.0 - t * 0.7),
        |t| 40.0 * t,
        2,
    );
    let shape = order3(path, 7.0, |t| 1.0 - 0.85 * t, |t| t * std::f64::consts::PI, 256);
    let mesh = extract_mesh(
        &shape,
        Vector3::new(-25.0, -25.0, -5.0),
        Vector3::new(25.0, 25.0, 45.0),
        64,
    );
    assert!(mesh.indices.len() / 3 > 200, "Horn should have >200 triangles");
    write_stl(&mesh, &output_dir().join("order3_horn.stl")).unwrap();
}
```

**Step 2: Run all integration tests**

Run: `cargo test -p monad-sdf --test eigenforms_test -- --test-threads=1`
Expected: All 4 tests PASS. STL files written to the temp directory.

**Step 3: Commit**

```bash
git add crates/monad-sdf/tests/
git commit -m "test: add eigenform integration tests — all 4 orders generate STL"
```

---

## Phase 1 Acceptance Criteria

Phase 1 is complete when:

- [ ] `cargo test --workspace` passes all tests
- [ ] `cargo run -p monad-server` starts the WebSocket server
- [ ] `npm run dev` (in `frontend/`) starts the React app
- [ ] Clicking each eigenform button (Sphere, Cone, Helix, Horn) renders the correct 3D shape
- [ ] STL files can be exported for all eigenforms
- [ ] All eigenforms are visually correct (cone tapers to a point, helix spirals, horn curves and tapers)

---

## Future Phases (Outlined)

### Phase 2: OCCT Integration + BRep
- Create `libmonad_brep` C++ shim (~2000 lines wrapping OCCT)
- Create `monad-brep-sys` and `monad-brep` Rust crates
- Implement: make_box, make_cylinder, extrude, revolve, fuse, cut, fillet
- Add STEP export
- Add `monad-geo` unified geometry dispatch layer
- Bridge: BRep → SDF (tessellate + voxelize), SDF → BRep (mesh → faceted BRep)

### Phase 3: Parametric Engine + DSL
- `monad-engine`: Timeline, ParamStore, DependencyGraph, incremental evaluation
- `monad-dsl`: Parser (pest or nom), AST, type checker, Order constraint validation
- Command bar in frontend
- Parameter changes propagate and re-evaluate

### Phase 4: Full Frontend
- React Flow node graph for parametric relationships
- Timeline panel (horizontal, Fusion-style)
- 2D sketch view (SVG/Canvas constraint solver)
- Property panel
- Face/edge selection via raycasting

### Phase 5: Advanced Features
- Order 4: Reaction-diffusion feedback loop on voxel grid
- GPU acceleration: wgpu compute shaders for SDF evaluation
- Generative design: topology optimization
- Lattice infill: TPMS implicit functions
- Tauri desktop packaging
