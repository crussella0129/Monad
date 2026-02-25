# Monad CAD — Architecture Design

*2026-02-25 — Validated through collaborative brainstorming*

---

## 1. Vision

Monad is a parametric CAD application that proves the **Orders of Morphology** framework — a generative morphology system classifying all constructed forms by the degrees of freedom in their generating rule.

The universal shape equation:

```
S(s,t) = P(t) + F(s,t)( C(s) )
```

Where:
- **C(s)** — cross-section generator (what is being moved)
- **P(t)** — path through space (where it moves)
- **F(s,t)** — transformation field (how it changes)

Five orders classify shapes by the functional dependence of F:

| Order | F depends on | Eigenform | CAD operation |
|-------|-------------|-----------|---------------|
| 0 | nothing | Circle/polygon | Primitive sketch |
| 1 | t only | Cone | Extrude, revolve, taper |
| 2 | path frame R(t) | Helix | Sweep, pipe, twisted extrusion |
| 3 | (s, t) fully | Horn/tusk | Loft, centerline loft |
| 4 | (s, t, S) | Turing pattern | Reactive/feedback morphology |

Monad synthesizes:
- **Rhino-style freedom** — direct 3D modeling with a command bar
- **Grasshopper-style parametric synthesis** — node graph for parametric relationships
- **Fusion-style timeline** — linear history as primary construction narrative
- **Code editor** — DSL expressions for mathematical precision
- **Generative design** — locally computed topology optimization and lattice infill

The software is engineering and manufacturing grade: dimensionally accurate, STEP-exportable, and reliable for precision parts.

---

## 2. Architecture Overview

### Design Principle

**C++ handles only what takes decades of PhD work to get right: BRep boolean operations, NURBS surface-surface intersections, and STEP format compliance. Everything else is Rust.**

```
+-------------------------------------------------------------+
|                     100% Rust Application                    |
|                                                              |
|  +------------------+  +------------+  +-----------------+  |
|  | monad-engine     |  | monad-dsl  |  | monad-server    |  |
|  | Timeline, DAG,   |  | Parser,    |  | Axum WebSocket, |  |
|  | Params, Eval     |  | AST, Types |  | REST, mesh xfer |  |
|  +--------+---------+  +-----+------+  +--------+--------+  |
|           |                   |                  |           |
|  +--------v-------------------v------------------v--------+  |
|  |                      monad-geo                         |  |
|  |           Unified geometry dispatch layer              |  |
|  +------------------+-----------------------+-------------+  |
|  |   monad-brep     |       monad-sdf                    |  |
|  |   Safe Rust      |       PURE RUST SDF Engine          |  |
|  |   wrapper over   |       Fidget JIT evaluation         |  |
|  |   OCCT FFI       |       Custom primitives + CSG       |  |
|  |                  |       isosurface (mesh extraction)   |  |
|  |                  |       Rayon parallel sampling        |  |
|  |                  |       Sparse octree grid             |  |
|  +--------+---------+       (no C++ dependency)           |  |
|  | monad-brep-sys   |                                     |  |
|  | Raw FFI bindings |                                     |  |
|  +--------+---------+-------------------------------------+  |
|           | C ABI (extern "C")                               |
|  +--------v--------------+                                   |
|  | libmonad_brep.so      |  <-- ONLY C++ in the project     |
|  | (~2000 lines C++ shim)|                                   |
|  | Links: OCCT           |  BRep, NURBS, STEP, Booleans,    |
|  | Exposes: C ABI        |  Fillets, Tessellation           |
|  +------------------------+                                  |
|                                                              |
|  +--------------------------+  +--------------------------+  |
|  | monad-app (Tauri 2.x)   |  | frontend/ (React+Three)  |  |
|  +--------------------------+  +--------------------------+  |
+-------------------------------------------------------------+
```

### Why This Architecture

1. **OCCT in C++**: The only production-grade open-source BRep kernel (24 years of development). Manufacturing-grade STEP export. Boolean edge cases handled that no pure Rust kernel can match.

2. **SDF engine in pure Rust** (replaces PicoGK): SDF math is simple (`union = min(a,b)`). Fidget's JIT compilation is potentially faster than PicoGK's OpenVDB-based approach for complex expressions. Purpose-built for the Orders of Morphology equation. One less C++ dependency.

3. **Rust application layer**: Memory-safe parametric engine, DSL parser, web server. No garbage collector. Tauri is 10x lighter than Electron.

4. **React + Three.js frontend**: 3D-first interaction with face selection, sketching on faces, real-time mesh updates via WebSocket.

---

## 3. The C++ Boundary — `libmonad_brep`

The only non-Rust code in the project. A shared library (~2000 lines) wrapping OCCT behind a flat C ABI.

### C API Surface

```c
// === Lifecycle ===
void monad_brep_init();
void monad_brep_shutdown();

// === Primitives ===
BRepHandle brep_make_box(Vec3 corner, double dx, double dy, double dz);
BRepHandle brep_make_cylinder(Vec3 axis_origin, Vec3 axis_dir, double r, double h);
BRepHandle brep_make_sphere(Vec3 center, double r);

// === Operations ===
BRepHandle brep_extrude(BRepHandle profile, Vec3 dir, double distance);
BRepHandle brep_revolve(BRepHandle profile, Vec3 axis_origin, Vec3 axis_dir, double angle);
BRepHandle brep_sweep(BRepHandle profile, BRepHandle spine);      // Order 2
BRepHandle brep_loft(BRepHandle* sections, int count);            // Order 3
BRepHandle brep_fillet(BRepHandle solid, int* edge_ids, int n, double radius);
BRepHandle brep_chamfer(BRepHandle solid, int* edge_ids, int n, double distance);

// === Booleans (OCCT's strength) ===
BRepHandle brep_fuse(BRepHandle a, BRepHandle b);
BRepHandle brep_cut(BRepHandle a, BRepHandle b);
BRepHandle brep_common(BRepHandle a, BRepHandle b);

// === Sketching ===
SketchHandle sketch_on_face(BRepHandle solid, int face_id);
void sketch_line(SketchHandle s, Vec2 start, Vec2 end);
void sketch_arc(SketchHandle s, Vec2 center, double r, double a0, double a1);
void sketch_spline(SketchHandle s, Vec2* points, int count, int degree);
BRepHandle sketch_to_wire(SketchHandle s);
BRepHandle sketch_to_face(SketchHandle s);

// === Export ===
bool brep_export_step(BRepHandle solid, const char* path);
bool brep_export_stl(BRepHandle solid, const char* path, double deflection);

// === Tessellation (for Three.js rendering) ===
MeshData brep_tessellate(BRepHandle solid, double deflection);

// === Topology queries (for face selection in viewport) ===
int brep_face_count(BRepHandle solid);
bool brep_ray_hit(BRepHandle solid, Vec3 origin, Vec3 dir, Vec3* hit, int* face_id);

// === Cleanup ===
void brep_destroy(BRepHandle h);
void sketch_destroy(SketchHandle h);
void mesh_data_free(MeshData m);
```

Each function is ~5-30 lines of C++ wrapping one OCCT call. All handles are opaque `void*` pointers. All structs are `#pragma pack(1)` POD types. No exceptions cross the ABI boundary.

---

## 4. Pure Rust SDF Engine — `monad-sdf`

Replaces PicoGK. Purpose-built for the Orders of Morphology.

### Components

| Module | Purpose | Implementation |
|--------|---------|---------------|
| `primitives` | Sphere, box, cylinder, torus, plane SDFs | Hand-written (~200 lines) |
| `csg` | Union, intersection, difference, smooth blend | `min/max` + smooth variants (~50 lines) |
| `transform` | Translate, rotate, scale, twist, bend, taper | Matrix transforms on SDF input (~100 lines) |
| `transport` | Orders 0-4 shape equation evaluation | Core of the framework |
| `tpms` | Gyroid, Schwarz P/D, diamond lattice | Trigonometric implicit functions |
| `field` | Scalar/vector fields for Order 4 feedback | Grid-based reaction-diffusion |
| `grid` | Sparse octree voxel storage | Adaptive resolution |
| `mesh` | Marching cubes / dual contouring | Via `isosurface` crate |
| `eval` | JIT-compiled SDF evaluation | Via `fidget` crate |

### Orders of Morphology Implementation

```rust
// Order 0 — Primitive: S = C(s)
fn order0(section: &dyn Sdf, point: Vec3) -> f64 {
    section.evaluate(point)
}

// Order 1 — Rigid Transport: S(s,t) = P(t) + F(t) * C(s)
fn order1(path: &dyn Path, section: &dyn Sdf, scale: fn(f64)->f64,
          point: Vec3, samples: usize) -> f64 {
    // For each sample along path, compute transformed section SDF
    // Return minimum distance (union of all transformed sections)
}

// Order 2 — Frame Transport: F = R(t) from path geometry
fn order2(path: &dyn Path, section: &dyn Sdf, frame: FrameType,
          point: Vec3) -> f64 {
    // Compute Frenet-Serret or Bishop frame at closest path point
    // Transform query point into local frame, evaluate section SDF
}

// Order 3 — Section Evolution: F(s,t) fully general
fn order3(path: &dyn Path, section: &dyn Sdf, morph: &dyn MorphField,
          point: Vec3) -> f64 {
    // Section varies along path: morph field controls scale, rotation,
    // shape interpolation at each t
}

// Order 4 — Reactive: F(s,t,S) depends on output
fn order4(substrate: &Voxels, reaction: ReactionParams,
          iterations: usize) -> Voxels {
    // Iterative feedback: reaction-diffusion on voxel grid
    // Each iteration reads the current field and writes the next
}
```

### Eigenform Generators

Built-in presets that generate the canonical form of each order:

- **Order 1 — Cone**: `Transport(Line, Circle, scale: t -> 1-t)`
- **Order 2 — Helix**: `Transport(Helix(kappa=const, tau=const), Circle, frame: FrenetSerret)`
- **Order 3 — Horn**: `Transport(Spiral, Ellipse, morph: MinVariation)`
- **Order 4 — Turing**: `Reactive(Horn, ReactionDiffusion(da, di, ratio), 500)`

### Key Dependencies

- `fidget` — JIT-compiled SDF expression evaluation (MPL 2.0)
- `isosurface` — Marching cubes + dual contouring mesh extraction (zero deps)
- `rayon` — Parallel grid sampling
- `nalgebra` or `glam` — Linear algebra

---

## 5. Rust Crate Structure

```
monad/
+-- Cargo.toml                      (workspace)
+-- crates/
|   +-- monad-brep-sys/             # Raw FFI to libmonad_brep
|   |   +-- build.rs               # Compiles C++ shim, links OCCT
|   |   +-- src/lib.rs             # extern "C" declarations
|   |   +-- cpp/                   # ~2000 lines C++ shim
|   |       +-- monad_brep.h
|   |       +-- monad_brep.cpp
|   +-- monad-brep/                 # Safe Rust BRep wrapper
|   |   +-- src/lib.rs             # BRepShape(Drop), Sketch, Result<>
|   +-- monad-sdf/                  # Pure Rust SDF engine
|   |   +-- src/
|   |       +-- primitives.rs      # SDF primitives
|   |       +-- csg.rs             # Boolean operations
|   |       +-- transform.rs       # Spatial transforms
|   |       +-- transport.rs       # Orders 0-4 evaluation
|   |       +-- tpms.rs            # Lattice implicit functions
|   |       +-- field.rs           # Scalar/vector fields
|   |       +-- grid.rs            # Sparse octree
|   |       +-- mesh.rs            # Mesh extraction
|   |       +-- eval.rs            # Fidget JIT integration
|   |       +-- lib.rs
|   +-- monad-geo/                  # Unified geometry dispatch
|   |   +-- src/lib.rs             # GeomHandle enum, kernel routing, bridge
|   +-- monad-dsl/                  # DSL parser + AST + type checker
|   |   +-- src/
|   |       +-- lexer.rs
|   |       +-- parser.rs          # pest or nom
|   |       +-- ast.rs             # Shape, Transport, Section, Path nodes
|   |       +-- types.rs           # Order type system + constraint checking
|   |       +-- eval.rs            # AST -> geometry operations
|   +-- monad-engine/               # Parametric engine
|   |   +-- src/
|   |       +-- timeline.rs        # Ordered steps, invalidation, replay
|   |       +-- params.rs          # Named params, ranges, sliders
|   |       +-- dag.rs             # Dependency graph, incremental eval
|   |       +-- lib.rs
|   +-- monad-server/               # Axum web server
|   |   +-- src/
|   |       +-- ws.rs              # WebSocket binary mesh streaming
|   |       +-- api.rs             # REST endpoints (timeline, params)
|   |       +-- main.rs
|   +-- monad-app/                  # Tauri desktop application
|       +-- src-tauri/
+-- frontend/                       # React + Three.js + Vite
|   +-- src/
|   |   +-- viewport/              # Three.js 3D viewport + raycasting
|   |   +-- timeline/              # Horizontal timeline panel
|   |   +-- graph/                 # React Flow node graph
|   |   +-- editor/                # Monaco DSL editor
|   |   +-- sketch/                # 2D parametric sketch view
|   |   +-- command/               # Command bar (Rhino-style)
|   |   +-- properties/            # Property panel
|   +-- package.json
+-- docs/plans/                     # Design documents
```

---

## 6. The Monad DSL

The DSL maps to the paper's bracket notation. It serves as:
- The command bar language (type commands to create timeline steps)
- The code editor language (full parametric definitions)
- The serialization format for the node graph AST

### Syntax

```
// Order 0 — Primitive
shape disk = Section[Circle(radius: 10)]

// Order 1 — Eigenform (Cone)
shape cone = Transport[
    path: Line(start: [0,0,0], end: [0,0,50]),
    transform: Scale(factor: t -> 1.0 - t),
    section: Circle(radius: 20)
]

// Order 2 — Eigenform (Helix)
shape helix_tube = Transport[
    path: Helix(radius: 30, pitch: 10, turns: 4),
    frame: FrenetSerret,
    section: Circle(radius: 3)
]

// Order 3 — Eigenform (Horn)
shape horn = Transport[
    path: Spiral(radius: t -> 40*(1-t), height: t -> 80*t),
    transform: Morph(
        scale: t -> 1.0 - 0.9*t,
        rotate: t -> t * 2*PI
    ),
    section: Ellipse(a: 15, b: 10)
]

// Order 4 — Reactive (Turing pattern)
shape turing_shell = Reactive[
    substrate: horn,
    field: ReactionDiffusion(
        activator_rate: 0.04,
        inhibitor_rate: 0.01,
        diffusion_ratio: 4.0,
        iterations: 500
    ),
    effect: Displacement(amplitude: 2.0)
]

// Boolean composition
shape hollow = horn - Offset(horn, distance: -2.0)

// Parameters (exposed as sliders in UI)
param radius: float = 10.0  [min: 1, max: 50, step: 0.5]
param turns: int = 4        [min: 1, max: 20]

// CAD operations (timeline steps)
sketch s1 on face(solid, 0) {
    line [0,0] -> [20,0]
    line [20,0] -> [20,10]
    arc center: [10,10] radius: 10 from: 0 to: PI
    line [0,10] -> [0,0]
}
extrude s1 distance: 15
fillet edges: [2, 5, 8] radius: 2.0
```

### Type System

The DSL enforces Order constraints:

| Type | Constraint | Valid in Orders |
|------|-----------|----------------|
| `Section` | `C(s)` — parametric curve/region | All |
| `Path` | `P(t)` — curve through space | 1+ |
| `Scale` | `F(t)` — uniform on section (no s dependence) | 1 |
| `Frame` | `R(t)` — derived from path geometry | 2 |
| `Morph` | `F(s,t)` — varies with section and path | 3 |
| `Reactive` | `F(s,t,S)` — depends on output | 4 |

The type checker reports: "This is an Order 3 operation — the transform depends on both s and t" if you try to use a Morph where only a Scale is expected.

### AST as Single Source of Truth

The AST is the canonical representation. Both the code editor and node graph are views:

```
Code Editor  <-->  AST  <-->  Node Graph
                    |
              Evaluation
                    |
         monad-geo (BRep or SDF)
                    |
            Triangle Mesh
                    |
              Three.js
```

---

## 7. Parametric Engine

### Timeline

Every user action produces an immutable `TimelineStep`:

```rust
struct TimelineStep {
    id: StepId,                          // ULID
    order_index: usize,                  // Position in timeline
    operation: Operation,                // Sketch, Extrude, Boolean, Transport...
    inputs: Vec<GeomRef>,                // What geometry this consumes
    params: HashMap<String, ParamRef>,   // Parameterized inputs
    output: Option<GeomHandle>,          // Result (BRep or SDF)
    kernel: Kernel,                      // Which kernel executed this
    status: StepStatus,                  // Valid, Stale, Error
}

enum Kernel { Occt, Sdf }

enum Operation {
    // BRep operations (OCCT)
    Sketch(SketchData),
    Extrude { distance: ParamRef },
    Revolve { angle: ParamRef },
    Sweep { spine: GeomRef },
    Loft { sections: Vec<GeomRef> },
    Fillet { edges: Vec<i32>, radius: ParamRef },
    Chamfer { edges: Vec<i32>, distance: ParamRef },
    BoolUnion, BoolSubtract, BoolIntersect,

    // SDF operations (Rust)
    Transport { order: u8, path: GeomRef, section: GeomRef, transform: TransformDef },
    Primitive(SdfPrimitive),
    Lattice(LatticeSpec),
    Reactive(ReactionParams),

    // Bridge
    ToVoxels { resolution: f64 },
    ToBRep,

    // Export
    ExportStep(PathBuf),
    ExportStl(PathBuf),
}
```

### Parameter Propagation

Parameters can be defined anywhere and referenced downstream:

```rust
struct ParamStore {
    params: HashMap<String, ParamDef>,
    // When a param changes, all dependent steps are invalidated
}

struct ParamDef {
    name: String,
    value: ParamValue,
    range: Option<(f64, f64)>,
    step: Option<f64>,
}
```

When a parameter changes:
1. Find all `TimelineStep`s that reference it (via `dag.rs`)
2. Mark them as `Stale`
3. Re-evaluate in topological order
4. Send updated meshes to frontend

### Node Graph

The node graph is a visual view of the dependency DAG. Each timeline step is a node. Wires show parameter and geometry flow. Users can:
- Wire parameter outputs to operation inputs
- See which steps depend on which parameters
- Create fan-out (one shape feeding multiple operations)

---

## 8. Frontend Architecture

### Layout

```
+-------------------------------------------------------------+
|  Menu Bar                                                    |
+-----------+----------------------------------+---------+-----+
|           |                                  |         |     |
|  Param    |       3D Viewport                |Property |     |
|  Tree /   |       (Three.js)                 | Panel   |     |
|  Node     |                                  |         |     |
|  Graph    |  [face selection, orbit, pan]     |         |     |
|           |                                  |         |     |
|           |                                  |         |     |
+-----------+----------------------------------+---------+-----+
|  Command Bar (DSL input — Rhino-style)                       |
+--------------------------------------------------------------+
|  Timeline (horizontal, Fusion-style)                         |
|  [Sketch] -> [Extrude] -> [Fillet] -> [Boolean] -> ...       |
+--------------------------------------------------------------+
```

### Technology

| Component | Library | Purpose |
|-----------|---------|---------|
| 3D viewport | Three.js | WebGL rendering, raycasting |
| Node graph | React Flow | Visual parametric graph |
| Code editor | Monaco Editor | DSL editing, syntax highlighting |
| Sketch view | Custom SVG/Canvas | 2D parametric sketching |
| Timeline | Custom React component | Horizontal step sequence |
| Transport | WebSocket (binary) | Real-time mesh updates |

### Data Flow: User Click → Geometry

```
1. User clicks in viewport
   -> Three.js raycasts locally for initial feedback
   -> Frontend sends ray (origin + direction) via WebSocket

2. Backend receives ray
   -> monad-brep::ray_hit(ray) or monad-sdf::ray_hit(ray)
   -> Returns: hit_point, face_id (BRep) or surface_normal (SDF)

3. User selects "Extrude" from toolbar or types "extrude 20"
   -> Frontend sends command to backend

4. Backend processes
   -> monad-dsl parses "extrude 20"
   -> monad-engine creates TimelineStep
   -> monad-geo dispatches to appropriate kernel
   -> monad-brep::extrude(face, direction, 20.0) via OCCT

5. Result mesh sent to frontend
   -> monad-brep::tessellate(result) -> triangle mesh
   -> Binary buffer (positions + normals + indices) via WebSocket
   -> Three.js updates the scene
```

---

## 9. GPU Acceleration — Exploration Required

### The Opportunity

SDF evaluation is embarrassingly parallel — each point in a 3D grid can be evaluated independently. A 256^3 grid has ~16.7 million evaluations. On CPU with Rayon, this is fast. On GPU, it could be 10-100x faster.

### Where GPU Could Help

| Operation | CPU Baseline | GPU Potential | Speedup Estimate |
|-----------|-------------|---------------|-----------------|
| SDF grid evaluation | Rayon (all cores) | Compute shader (thousands of threads) | 10-50x |
| Marching cubes | Single-threaded (isosurface crate) | GPU marching cubes | 5-20x |
| Reaction-diffusion (Order 4) | Iterative grid update | Compute shader per iteration | 20-100x |
| BRep tessellation | OCCT (CPU) | Not applicable | N/A |
| BRep booleans | OCCT (CPU) | Not applicable | N/A |
| Mesh rendering | Three.js WebGL | Already GPU | N/A |

### GPU Technology Options

| Technology | Language | Cross-platform | Rust Support | Maturity |
|-----------|---------|---------------|-------------|----------|
| **wgpu** (WebGPU) | WGSL shaders | Linux/Win/Mac/Web | Native Rust | Production |
| **Vulkan compute** | GLSL/SPIR-V | Linux/Win/Android | `ash` / `vulkano` | Production |
| **CUDA** | CUDA C++ | NVIDIA only | `cuda-rs` (limited) | Production |
| **OpenCL** | OpenCL C | All GPUs | `ocl` crate | Mature but declining |
| **Metal compute** | MSL | macOS/iOS only | `metal-rs` | Production |

### Recommended: `wgpu` (WebGPU via Rust)

`wgpu` is the clear winner for Monad:

1. **Cross-platform**: Translates to Vulkan (Linux), DirectX 12 (Windows), Metal (macOS), and WebGPU (browser). Matches our Linux-first + Tauri + web deployment targets.
2. **Native Rust**: First-class Rust API, maintained by the `gfx-rs` team. No FFI.
3. **Compute shaders**: WGSL compute shaders for SDF evaluation and marching cubes.
4. **Same API for rendering**: Could eventually replace Three.js with a wgpu-based viewport for the desktop app (Tauri), keeping Three.js for the web version.
5. **Tauri integration**: wgpu works inside Tauri windows.

### What GPU-Accelerated SDF Looks Like

```wgsl
// WGSL compute shader for SDF grid evaluation
@group(0) @binding(0) var<storage, read> params: SdfParams;
@group(0) @binding(1) var<storage, read_write> grid: array<f32>;

@compute @workgroup_size(8, 8, 8)
fn evaluate_sdf(@builtin(global_invocation_id) id: vec3<u32>) {
    let resolution = params.resolution;
    let bbox_min = params.bbox_min;
    let voxel_size = params.voxel_size;

    let p = bbox_min + vec3<f32>(id) * voxel_size;
    let index = id.x + id.y * resolution + id.z * resolution * resolution;

    // Evaluate SDF at point p
    grid[index] = sdf_evaluate(p, params);
}
```

### Stability Risks

| Risk | Severity | Mitigation |
|------|----------|------------|
| GPU driver bugs | Medium | wgpu abstracts driver differences; fallback to CPU Rayon path |
| Driver availability (headless servers, CI) | High | CPU path must always work; GPU is optional acceleration |
| Shader compilation latency | Low | Compile shaders at startup; cache SPIR-V |
| Memory transfer overhead | Medium | For small grids, CPU may be faster due to PCIe transfer cost |
| Precision (f32 vs f64) | High | GPUs typically use f32; BRep precision requires f64 (CPU only). SDF can tolerate f32. |
| Platform inconsistency | Low | wgpu handles this; test on all targets |

### Decision Framework

**GPU is net positive IF:**
- SDF grid resolution > ~128^3 (below this, CPU Rayon is fast enough)
- Order 4 reaction-diffusion with >100 iterations (iterative GPU compute shines)
- Interactive SDF preview (real-time parameter changes need fast re-evaluation)

**GPU is net negative IF:**
- Most operations are BRep (OCCT is CPU-only, GPU can't help)
- Target hardware lacks discrete GPU (integrated GPUs may not outperform Rayon)
- It blocks shipping (GPU codepath adds testing surface area)

### Recommended Strategy

1. **Ship with CPU-only** (Rayon parallel SDF + isosurface marching cubes). This works everywhere, is simpler, and is fast enough for most use cases.
2. **Add wgpu compute as optional acceleration** behind a feature flag. Users with capable GPUs get 10-50x SDF speedup. Users without GPU lose nothing.
3. **Profile before optimizing**: Measure actual SDF evaluation time with Rayon. If it's already sub-second for typical grids, GPU may not be worth the complexity yet.
4. **Order 4 is the strongest GPU case**: Reaction-diffusion is hundreds of iterations of grid updates — this is where GPU compute is transformative, not optional.

### Open Questions for GPU Exploration

- Can wgpu compute shaders express Fidget's JIT-compiled SDF trees, or do we need a different SDF representation for GPU?
- What is the crossover grid resolution where GPU beats Rayon on typical hardware?
- Should the desktop app (Tauri) use wgpu for the 3D viewport directly instead of Three.js, unifying the rendering and compute pipelines?
- Can we use GPU for real-time SDF raymarching (rendering implicit surfaces without mesh extraction) as a preview mode?

---

## 10. Technology Stack Summary

| Layer | Technology | Language |
|-------|-----------|---------|
| BRep geometry | OCCT (via C ABI shim) | C++ (~2000 lines) |
| SDF geometry | Custom engine + Fidget + isosurface | Rust (pure) |
| Parametric engine | monad-engine | Rust |
| DSL | monad-dsl (pest or nom) | Rust |
| Web server | Axum | Rust |
| Desktop wrapper | Tauri 2.x | Rust |
| Frontend framework | React + TypeScript | TypeScript |
| 3D viewport | Three.js | TypeScript |
| Node graph | React Flow | TypeScript |
| Code editor | Monaco Editor | TypeScript |
| GPU compute (future) | wgpu (WebGPU) | Rust + WGSL |
| Build (C++) | CMake (for libmonad_brep) | — |
| Build (Rust) | Cargo workspace | — |
| Build (Frontend) | Vite | — |
| Storage | SQLite + file blobs | — |
| Platform | Linux-first, cross-platform | — |
| License | GPL v3 | — |

---

## 11. Bridge Between Kernels

Operations that cross the BRep/SDF boundary:

### BRep -> SDF (entering computational mode)

```
OCCT BRep shape
    -> brep_tessellate() -> triangle mesh
    -> monad-sdf::voxelize_mesh(mesh, resolution) -> SDF grid
```

Use case: User designs a precise BRep part, then wants to apply generative design (topology optimization, lattice infill) to it.

### SDF -> BRep (returning to precision mode)

```
SDF grid
    -> monad-sdf::extract_mesh() -> triangle mesh (marching cubes)
    -> brep_from_mesh() -> faceted BRep (triangulated solid)
    -> brep_export_step() -> STEP file
```

Use case: User generates an organic form via Orders of Morphology, then needs to export as STEP for manufacturing.

**Important limitation**: SDF -> BRep produces a faceted (tessellated) BRep, not smooth NURBS surfaces. The STEP file will contain triangles, not analytic surfaces. This is a fundamental representation gap, not a tooling gap. For smooth STEP output, the user should work in BRep mode (OCCT) from the start.

---

## 12. Key Decisions Log

| Decision | Choice | Rationale |
|----------|--------|-----------|
| Primary language | Rust | Memory safety, performance, Cargo ecosystem, Tauri alignment |
| BRep kernel | OCCT (C++ via FFI) | 24 years of development, manufacturing-grade booleans, STEP export |
| SDF engine | Pure Rust (custom) | SDF math is simple, Fidget JIT, purpose-built for Orders of Morphology |
| Why not PicoGK | Replaced by Rust SDF | Eliminates C# dependency, one less C++ lib, tailored to our framework |
| Why not all C++ | Application safety | Parametric engine, DSL, web server benefit from Rust's guarantees |
| Why not all Rust | BRep maturity | Truck (Rust BRep) is beta; OCCT is production-grade |
| Why not OpenNURBS | Not a kernel | No booleans, no intersections, no meshing — just a file format library |
| Frontend | React + Three.js | Mature ecosystem, Three.js for WebGL, Monaco for code editing |
| Desktop | Tauri 2.x | Rust-native, Linux-first, 10x lighter than Electron |
| GPU strategy | CPU-first, wgpu optional | Ship fast, add GPU acceleration where profiling shows need |

---

## References

- Orders of Morphology paper: `Scribblings/Orders_of_Morphology.md`
- Monad 0.0.1 architecture baseline: `Monad/0.0.1/`
- Monad 0.0.2 design specifications: `Monad/0.0.2/`
- OCCT documentation: https://dev.opencascade.org/doc/overview/html/
- Fidget (SDF JIT): https://github.com/mkeeter/fidget
- isosurface (mesh extraction): https://github.com/swiftcoder/isosurface
- Truck (Rust BRep reference): https://github.com/ricosjp/truck
- wgpu (WebGPU for Rust): https://github.com/gfx-rs/wgpu
- Tauri: https://tauri.app/
- PicoGK runtime C API: https://github.com/leap71/PicoGKRuntime
