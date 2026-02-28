//! Shape Gallery — showcases the full Crusst geometry kernel.
//!
//! Each gallery entry produces a `Shape` via the Crusst builder API,
//! meshes it, and returns the result for WebSocket or REST consumption.

use crusst::blend;
use crusst::builder::Shape;
use crusst::feature;
use crusst::types::{MeshSettings, TriangleMesh};
use nalgebra::Vector3;
use serde::Serialize;

// ---------------------------------------------------------------------------
// Data types
// ---------------------------------------------------------------------------

/// Category of a gallery entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Category {
    Primitive,
    Csg,
    Blend,
    Showcase,
}

/// Metadata for one gallery item (no mesh data — cheap to list).
#[derive(Debug, Clone, Serialize)]
pub struct GalleryEntry {
    pub id: &'static str,
    pub category: Category,
    pub name: &'static str,
    pub description: &'static str,
}

/// Result of generating a gallery mesh.
pub struct GalleryResult {
    pub entry: GalleryEntry,
    pub mesh: TriangleMesh,
}

// ---------------------------------------------------------------------------
// Gallery catalogue
// ---------------------------------------------------------------------------

/// All gallery entries in display order.
pub fn gallery_entries() -> Vec<GalleryEntry> {
    vec![
        // -- Primitives -------------------------------------------------------
        GalleryEntry {
            id: "primitive-sphere",
            category: Category::Primitive,
            name: "Sphere",
            description: "Unit sphere (radius 5) centered at origin",
        },
        GalleryEntry {
            id: "primitive-box3",
            category: Category::Primitive,
            name: "Box",
            description: "Axis-aligned box with half-extents (5, 3, 4)",
        },
        GalleryEntry {
            id: "primitive-cylinder",
            category: Category::Primitive,
            name: "Cylinder",
            description: "Capped cylinder (radius 4, height 10) along Y axis",
        },
        GalleryEntry {
            id: "primitive-torus",
            category: Category::Primitive,
            name: "Torus",
            description: "Torus in XZ plane (major 6, minor 2)",
        },
        GalleryEntry {
            id: "primitive-capsule",
            category: Category::Primitive,
            name: "Capsule",
            description: "Sphere-swept segment (radius 3, length 10) along Y",
        },
        GalleryEntry {
            id: "primitive-rounded-box",
            category: Category::Primitive,
            name: "Rounded Box",
            description: "Box with rounded edges (half-extents 5/3/4, radius 0.8)",
        },
        GalleryEntry {
            id: "primitive-ellipsoid",
            category: Category::Primitive,
            name: "Ellipsoid",
            description: "Ellipsoid with semi-axes (6, 3, 4)",
        },
        GalleryEntry {
            id: "primitive-rounded-cylinder",
            category: Category::Primitive,
            name: "Rounded Cylinder",
            description: "Cylinder with filleted edges (radius 4, round 0.8, half-height 5)",
        },
        // -- CSG Operations ---------------------------------------------------
        GalleryEntry {
            id: "csg-union",
            category: Category::Csg,
            name: "Sharp Union",
            description: "Boolean union of sphere and box — shows crisp junction",
        },
        GalleryEntry {
            id: "csg-difference",
            category: Category::Csg,
            name: "Sharp Difference",
            description: "Box minus cylinder — creates a through-hole",
        },
        GalleryEntry {
            id: "csg-intersect",
            category: Category::Csg,
            name: "Sharp Intersection",
            description: "Intersection of sphere and box — lens shape",
        },
        GalleryEntry {
            id: "csg-smooth-union",
            category: Category::Csg,
            name: "Smooth Union",
            description: "Two spheres blended with k=2.0 — organic junction",
        },
        GalleryEntry {
            id: "csg-smooth-difference",
            category: Category::Csg,
            name: "Smooth Difference",
            description: "Box with smooth cylindrical bore (k=1.5)",
        },
        GalleryEntry {
            id: "csg-round-union",
            category: Category::Csg,
            name: "Round Union",
            description: "Two boxes joined with circular fillet (r=1.5)",
        },
        GalleryEntry {
            id: "csg-chamfer-union",
            category: Category::Csg,
            name: "Chamfer Union",
            description: "Two cylinders joined with chamfered edge (k=1.0)",
        },
        // -- Blend Profiles ---------------------------------------------------
        GalleryEntry {
            id: "blend-g1-fillet",
            category: Category::Blend,
            name: "G1 Fillet",
            description: "Box with G1 tangent-continuous fillet on all edges",
        },
        GalleryEntry {
            id: "blend-g2-fillet",
            category: Category::Blend,
            name: "G2 Fillet",
            description: "Box with G2 curvature-continuous circular arc fillet",
        },
        GalleryEntry {
            id: "blend-g3-fillet",
            category: Category::Blend,
            name: "G3 Fillet",
            description: "Box with G3 smoothest fillet (quintic smoothstep)",
        },
        GalleryEntry {
            id: "blend-equal-chamfer",
            category: Category::Blend,
            name: "Equal Chamfer",
            description: "Box with equal-distance 45-degree chamfer on all edges",
        },
        GalleryEntry {
            id: "blend-parabolic-fillet",
            category: Category::Blend,
            name: "Parabolic Fillet",
            description: "Box with parabolic profile fillet on all edges",
        },
        GalleryEntry {
            id: "blend-cycloidal-fillet",
            category: Category::Blend,
            name: "Cycloidal Fillet",
            description: "Box with cycloidal profile fillet on all edges",
        },
        // -- Showcase Models --------------------------------------------------
        GalleryEntry {
            id: "showcase-mounting-bracket",
            category: Category::Showcase,
            name: "Mounting Bracket",
            description: "Base plate with posts and center mounting hole",
        },
        GalleryEntry {
            id: "showcase-pipe-tee",
            category: Category::Showcase,
            name: "Pipe Tee",
            description: "T-junction of two cylinders with smooth blend",
        },
        GalleryEntry {
            id: "showcase-bearing-housing",
            category: Category::Showcase,
            name: "Bearing Housing",
            description: "Rounded housing with internal cylindrical bore",
        },
        GalleryEntry {
            id: "showcase-filleted-bracket",
            category: Category::Showcase,
            name: "Filleted Bracket",
            description: "L-bracket with smooth G2 fillet at the junction",
        },
    ]
}

// ---------------------------------------------------------------------------
// Mesh generation settings
// ---------------------------------------------------------------------------

/// Fast settings for gallery meshes — optimized for interactive preview.
fn gallery_mesh_settings() -> MeshSettings {
    MeshSettings {
        max_depth: 6,
        min_depth: 3,
        edge_tolerance: 1e-4,
    }
}

// ---------------------------------------------------------------------------
// Shape builders — one function per entry
// ---------------------------------------------------------------------------

fn build_primitive_sphere() -> Shape {
    Shape::sphere(5.0)
}

fn build_primitive_box3() -> Shape {
    Shape::box3(5.0, 3.0, 4.0)
}

fn build_primitive_cylinder() -> Shape {
    Shape::cylinder(4.0, 10.0)
}

fn build_primitive_torus() -> Shape {
    Shape::torus(6.0, 2.0)
}

fn build_primitive_capsule() -> Shape {
    Shape::capsule(
        Vector3::new(0.0, -5.0, 0.0),
        Vector3::new(0.0, 5.0, 0.0),
        3.0,
    )
}

fn build_primitive_rounded_box() -> Shape {
    Shape::rounded_box(5.0, 3.0, 4.0, 0.8)
}

fn build_primitive_ellipsoid() -> Shape {
    Shape::ellipsoid(6.0, 3.0, 4.0)
}

fn build_primitive_rounded_cylinder() -> Shape {
    Shape::rounded_cylinder(4.0, 0.8, 5.0)
}

// -- CSG --

fn build_csg_union() -> Shape {
    let sphere = Shape::sphere(5.0);
    let bx = Shape::box3(4.0, 4.0, 4.0).translate(3.0, 0.0, 0.0);
    sphere.union(bx)
}

fn build_csg_difference() -> Shape {
    let bx = Shape::box3(5.0, 5.0, 5.0);
    let hole = Shape::cylinder(3.0, 15.0).translate(0.0, -2.0, 0.0);
    bx.subtract(hole)
}

fn build_csg_intersect() -> Shape {
    let sphere = Shape::sphere(5.0);
    let bx = Shape::box3(4.0, 4.0, 4.0);
    sphere.intersect(bx)
}

fn build_csg_smooth_union() -> Shape {
    let a = Shape::sphere(5.0);
    let b = Shape::sphere(5.0).translate(6.0, 0.0, 0.0);
    a.smooth_union(b, 2.0)
}

fn build_csg_smooth_difference() -> Shape {
    let bx = Shape::box3(6.0, 4.0, 6.0);
    let bore = Shape::cylinder(3.0, 15.0).translate(0.0, -2.0, 0.0);
    bx.smooth_subtract(bore, 1.5)
}

fn build_csg_round_union() -> Shape {
    let a = Shape::box3(4.0, 4.0, 4.0);
    let b = Shape::box3(4.0, 4.0, 4.0).translate(6.0, 0.0, 0.0);
    a.round_union(b, 1.5)
}

fn build_csg_chamfer_union() -> Shape {
    let a = Shape::cylinder(3.0, 8.0);
    let b = Shape::cylinder(3.0, 8.0).translate(4.0, 0.0, 0.0);
    a.chamfer_union(b, 1.0)
}

// -- Blend Profiles (all applied to the same base box shape for comparison) --

fn blend_base_box() -> Shape {
    Shape::box3(5.0, 3.0, 4.0)
}

fn blend_all_edges_target() -> Vec<crusst::feature::FeatureTarget> {
    vec![feature::ft(0, 0).all_edges()]
}

fn build_blend_g1_fillet() -> Shape {
    blend_base_box().fillet(blend::g1(1.2), blend_all_edges_target())
}

fn build_blend_g2_fillet() -> Shape {
    blend_base_box().fillet(blend::g2(1.2), blend_all_edges_target())
}

fn build_blend_g3_fillet() -> Shape {
    blend_base_box().fillet(blend::g3(1.2), blend_all_edges_target())
}

fn build_blend_equal_chamfer() -> Shape {
    blend_base_box().chamfer(blend::equal_chamfer(1.2), blend_all_edges_target())
}

fn build_blend_parabolic_fillet() -> Shape {
    blend_base_box().fillet(blend::parabolic(1.2), blend_all_edges_target())
}

fn build_blend_cycloidal_fillet() -> Shape {
    blend_base_box().fillet(blend::cycloidal(1.2), blend_all_edges_target())
}

// -- Showcase Models --

fn build_showcase_mounting_bracket() -> Shape {
    // Base plate
    let base = Shape::box3(10.0, 1.0, 8.0);

    // Two mounting posts
    let post1 = Shape::cylinder(2.0, 8.0).translate(-6.0, 1.0, 0.0);
    let post2 = Shape::cylinder(2.0, 8.0).translate(6.0, 1.0, 0.0);

    // Center mounting hole through the base
    let hole = Shape::cylinder(3.0, 5.0).translate(0.0, -1.0, 0.0);

    base.union(post1).union(post2).subtract(hole)
}

fn build_showcase_pipe_tee() -> Shape {
    // Horizontal pipe along X
    let horizontal = Shape::capsule(
        Vector3::new(-10.0, 0.0, 0.0),
        Vector3::new(10.0, 0.0, 0.0),
        3.0,
    );

    // Vertical branch along Y
    let vertical = Shape::capsule(
        Vector3::new(0.0, 0.0, 0.0),
        Vector3::new(0.0, 10.0, 0.0),
        3.0,
    );

    // Smooth blend for organic T-junction
    horizontal.smooth_union(vertical, 2.0)
}

fn build_showcase_bearing_housing() -> Shape {
    // Outer housing: rounded box
    let housing = Shape::rounded_box(8.0, 5.0, 8.0, 1.5);

    // Internal bore
    let bore = Shape::cylinder(3.5, 15.0).translate(0.0, -2.0, 0.0);

    housing.subtract(bore)
}

fn build_showcase_filleted_bracket() -> Shape {
    // Vertical plate
    let vertical = Shape::box3(1.5, 8.0, 6.0);
    // Horizontal plate
    let horizontal = Shape::box3(8.0, 1.5, 6.0).translate(3.25, -6.5, 0.0);

    // Join with round union for a smooth fillet at the L junction
    vertical.round_union(horizontal, 2.0)
}

// ---------------------------------------------------------------------------
// Central dispatch
// ---------------------------------------------------------------------------

/// Build the shape for a given gallery id.
fn build_shape(id: &str) -> Option<Shape> {
    Some(match id {
        // Primitives
        "primitive-sphere" => build_primitive_sphere(),
        "primitive-box3" => build_primitive_box3(),
        "primitive-cylinder" => build_primitive_cylinder(),
        "primitive-torus" => build_primitive_torus(),
        "primitive-capsule" => build_primitive_capsule(),
        "primitive-rounded-box" => build_primitive_rounded_box(),
        "primitive-ellipsoid" => build_primitive_ellipsoid(),
        "primitive-rounded-cylinder" => build_primitive_rounded_cylinder(),
        // CSG
        "csg-union" => build_csg_union(),
        "csg-difference" => build_csg_difference(),
        "csg-intersect" => build_csg_intersect(),
        "csg-smooth-union" => build_csg_smooth_union(),
        "csg-smooth-difference" => build_csg_smooth_difference(),
        "csg-round-union" => build_csg_round_union(),
        "csg-chamfer-union" => build_csg_chamfer_union(),
        // Blend profiles
        "blend-g1-fillet" => build_blend_g1_fillet(),
        "blend-g2-fillet" => build_blend_g2_fillet(),
        "blend-g3-fillet" => build_blend_g3_fillet(),
        "blend-equal-chamfer" => build_blend_equal_chamfer(),
        "blend-parabolic-fillet" => build_blend_parabolic_fillet(),
        "blend-cycloidal-fillet" => build_blend_cycloidal_fillet(),
        // Showcase
        "showcase-mounting-bracket" => build_showcase_mounting_bracket(),
        "showcase-pipe-tee" => build_showcase_pipe_tee(),
        "showcase-bearing-housing" => build_showcase_bearing_housing(),
        "showcase-filleted-bracket" => build_showcase_filleted_bracket(),
        _ => return None,
    })
}

/// Generate a mesh for the given gallery entry id.
///
/// Returns `None` if the id is not recognized.
pub fn generate_gallery_mesh(id: &str) -> Option<GalleryResult> {
    let shape = build_shape(id)?;
    let mesh = shape.mesh(gallery_mesh_settings());
    let entry = gallery_entries().into_iter().find(|e| e.id == id)?;
    Some(GalleryResult { entry, mesh })
}
