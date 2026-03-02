//! Shape Gallery — showcases the Crusst B-Rep geometry kernel.
//!
//! Each gallery entry produces a `Shape` via the Crusst builder API,
//! meshes it with curvature-driven adaptive tessellation, and returns
//! the result for WebSocket or REST consumption.

use crusst::builder::Shape;
use crusst::math::Point2;
use crusst::profile::Profile;
use crusst::types::TriangleMesh;
use serde::Serialize;

// ---------------------------------------------------------------------------
// Data types
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Category {
    Primitive,
    Profile,
    Transform,
    Showcase,
}

#[derive(Debug, Clone, Serialize)]
pub struct GalleryEntry {
    pub id: &'static str,
    pub category: Category,
    pub name: &'static str,
    pub description: &'static str,
}

pub struct GalleryResult {
    pub entry: GalleryEntry,
    pub mesh: TriangleMesh,
    pub shape: Shape,
}

// ---------------------------------------------------------------------------
// Gallery catalogue
// ---------------------------------------------------------------------------

pub fn gallery_entries() -> Vec<GalleryEntry> {
    vec![
        // -- Primitives (7) ---------------------------------------------------
        GalleryEntry {
            id: "primitive-sphere",
            category: Category::Primitive,
            name: "Sphere",
            description: "Sphere (radius 10) centered at origin",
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
            description: "Cylinder (radius 4, height 10) on Z axis",
        },
        GalleryEntry {
            id: "primitive-cone",
            category: Category::Primitive,
            name: "Cone",
            description: "Cone (base radius 6, height 12) on Z axis",
        },
        GalleryEntry {
            id: "primitive-torus",
            category: Category::Primitive,
            name: "Torus",
            description: "Torus on Z axis (major 6, minor 2)",
        },
        GalleryEntry {
            id: "primitive-wedge",
            category: Category::Primitive,
            name: "Wedge",
            description: "Triangular prism (10 x 8 x 6) on Z axis",
        },
        GalleryEntry {
            id: "primitive-capsule",
            category: Category::Primitive,
            name: "Capsule",
            description: "Hemisphere-capped cylinder (radius 3, height 10)",
        },
        // -- Profile (3) ------------------------------------------------------
        GalleryEntry {
            id: "profile-extruded-rect",
            category: Category::Profile,
            name: "Extruded Rectangle",
            description: "6x4 rectangle extruded 8 units along Z",
        },
        GalleryEntry {
            id: "profile-extruded-polygon",
            category: Category::Profile,
            name: "Extruded Hexagon",
            description: "Regular hexagon (radius 5) extruded 8 units",
        },
        GalleryEntry {
            id: "profile-revolved-circle",
            category: Category::Profile,
            name: "Revolved Ring",
            description: "Circular cross-section revolved around Z axis",
        },
        // -- Transform (4) ----------------------------------------------------
        GalleryEntry {
            id: "transform-translated-box",
            category: Category::Transform,
            name: "Translated Box",
            description: "Box translated by (10, 5, 0)",
        },
        GalleryEntry {
            id: "transform-rotated-cylinder",
            category: Category::Transform,
            name: "Rotated Cylinder",
            description: "Cylinder rotated 45 degrees around X axis",
        },
        GalleryEntry {
            id: "transform-scaled-sphere",
            category: Category::Transform,
            name: "Scaled Sphere",
            description: "Sphere uniformly scaled by 1.5x",
        },
        GalleryEntry {
            id: "transform-mirrored-wedge",
            category: Category::Transform,
            name: "Mirrored Wedge",
            description: "Wedge mirrored across the YZ plane",
        },
        // -- Showcase (3) -----------------------------------------------------
        GalleryEntry {
            id: "showcase-l-bracket",
            category: Category::Showcase,
            name: "L-Bracket",
            description: "L-shaped profile extruded into a structural bracket",
        },
        GalleryEntry {
            id: "showcase-revolved-bowl",
            category: Category::Showcase,
            name: "Revolved Bowl",
            description: "Bowl cross-section revolved 360 degrees",
        },
        GalleryEntry {
            id: "showcase-gear-blank",
            category: Category::Showcase,
            name: "Gear Blank",
            description: "Short, wide cylinder ready for tooth cutting",
        },
    ]
}

// ---------------------------------------------------------------------------
// Shape builders
// ---------------------------------------------------------------------------

fn build_primitive_sphere() -> Shape { Shape::sphere(10.0) }
fn build_primitive_box3() -> Shape { Shape::box3(5.0, 3.0, 4.0) }
fn build_primitive_cylinder() -> Shape { Shape::cylinder(4.0, 10.0) }
fn build_primitive_cone() -> Shape { Shape::cone(6.0, 0.0, 12.0) }
fn build_primitive_torus() -> Shape { Shape::torus(6.0, 2.0) }
fn build_primitive_wedge() -> Shape { Shape::wedge(10.0, 8.0, 6.0) }
fn build_primitive_capsule() -> Shape { Shape::capsule(3.0, 10.0) }

fn build_profile_extruded_rect() -> Shape {
    Shape::extrude(&Profile::rect(6.0, 4.0), 8.0)
}

fn build_profile_extruded_polygon() -> Shape {
    let n = 6;
    let r = 5.0;
    let points: Vec<Point2> = (0..n)
        .map(|i| {
            let angle = 2.0 * std::f64::consts::PI * i as f64 / n as f64;
            Point2::new(angle.cos() * r, angle.sin() * r)
        })
        .collect();
    Shape::extrude(&Profile::polygon(&points), 8.0)
}

fn build_profile_revolved_circle() -> Shape {
    // Circle cross-section (radius 2) centered at radial distance 6 from Z axis
    let n = 24;
    let points: Vec<Point2> = (0..n)
        .map(|i| {
            let angle = 2.0 * std::f64::consts::PI * i as f64 / n as f64;
            Point2::new(angle.cos() * 2.0, 6.0 + angle.sin() * 2.0)
        })
        .collect();
    Shape::revolve(&Profile::polygon(&points), 2.0 * std::f64::consts::PI)
}

fn build_transform_translated_box() -> Shape {
    Shape::box3(4.0, 3.0, 5.0).translate(10.0, 5.0, 0.0)
}

fn build_transform_rotated_cylinder() -> Shape {
    Shape::cylinder(3.0, 12.0).rotate_x(std::f64::consts::FRAC_PI_4)
}

fn build_transform_scaled_sphere() -> Shape {
    Shape::sphere(6.0).scale(1.5)
}

fn build_transform_mirrored_wedge() -> Shape {
    Shape::wedge(8.0, 6.0, 5.0).mirror_x()
}

fn build_showcase_l_bracket() -> Shape {
    let points = vec![
        Point2::new(0.0, 0.0),
        Point2::new(10.0, 0.0),
        Point2::new(10.0, 2.0),
        Point2::new(2.0, 2.0),
        Point2::new(2.0, 8.0),
        Point2::new(0.0, 8.0),
    ];
    Shape::extrude(&Profile::polygon(&points), 6.0)
}

fn build_showcase_revolved_bowl() -> Shape {
    // Bowl cross-section: U-shape with thin walls
    let points = vec![
        Point2::new(0.0, 1.0),
        Point2::new(0.0, 6.0),
        Point2::new(8.0, 6.0),
        Point2::new(8.0, 5.0),
        Point2::new(1.0, 5.0),
        Point2::new(1.0, 1.0),
    ];
    Shape::revolve(&Profile::polygon(&points), 2.0 * std::f64::consts::PI)
}

fn build_showcase_gear_blank() -> Shape {
    Shape::cylinder(8.0, 4.0)
}

// ---------------------------------------------------------------------------
// Central dispatch
// ---------------------------------------------------------------------------

pub fn build_shape(id: &str) -> Option<Shape> {
    Some(match id {
        "primitive-sphere" => build_primitive_sphere(),
        "primitive-box3" => build_primitive_box3(),
        "primitive-cylinder" => build_primitive_cylinder(),
        "primitive-cone" => build_primitive_cone(),
        "primitive-torus" => build_primitive_torus(),
        "primitive-wedge" => build_primitive_wedge(),
        "primitive-capsule" => build_primitive_capsule(),
        "profile-extruded-rect" => build_profile_extruded_rect(),
        "profile-extruded-polygon" => build_profile_extruded_polygon(),
        "profile-revolved-circle" => build_profile_revolved_circle(),
        "transform-translated-box" => build_transform_translated_box(),
        "transform-rotated-cylinder" => build_transform_rotated_cylinder(),
        "transform-scaled-sphere" => build_transform_scaled_sphere(),
        "transform-mirrored-wedge" => build_transform_mirrored_wedge(),
        "showcase-l-bracket" => build_showcase_l_bracket(),
        "showcase-revolved-bowl" => build_showcase_revolved_bowl(),
        "showcase-gear-blank" => build_showcase_gear_blank(),
        _ => return None,
    })
}

pub fn generate_gallery_mesh(id: &str) -> Option<GalleryResult> {
    let shape = build_shape(id)?;
    let mesh = shape.auto_mesh();
    let entry = gallery_entries().into_iter().find(|e| e.id == id)?;
    Some(GalleryResult { entry, mesh, shape })
}
