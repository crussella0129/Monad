use crusst::builder::Shape;
use crusst::types::TriangleMesh;

pub struct EigenformResult {
    pub name: String,
    pub order: u8,
    pub mesh: TriangleMesh,
    pub shape: Shape,
}

pub fn generate_eigenform(order: u8) -> EigenformResult {
    match order {
        0 => {
            let shape = Shape::sphere(10.0);
            let mesh = shape.auto_mesh();
            EigenformResult {
                name: "Sphere (Order 0)".into(),
                order: 0,
                mesh,
                shape,
            }
        }
        1 => {
            // Exact cone: base radius 12 at z=0, sharp tip at z=30
            let shape = Shape::cone(12.0, 0.0, 30.0);
            let mesh = shape.auto_mesh();
            EigenformResult {
                name: "Cone (Order 1)".into(),
                order: 1,
                mesh,
                shape,
            }
        }
        2 => {
            // Placeholder for sweep eigenform (Order 2 = frame transport)
            let shape = Shape::torus(15.0, 2.5);
            let mesh = shape.auto_mesh();
            EigenformResult {
                name: "Torus (Order 2)".into(),
                order: 2,
                mesh,
                shape,
            }
        }
        3 => {
            // Placeholder for loft eigenform (Order 3 = section evolution)
            let shape = Shape::cone(7.0, 1.0, 40.0);
            let mesh = shape.auto_mesh();
            EigenformResult {
                name: "Frustum (Order 3)".into(),
                order: 3,
                mesh,
                shape,
            }
        }
        _ => {
            let shape = Shape::sphere(5.0);
            let mesh = shape.auto_mesh();
            EigenformResult {
                name: "Unknown".into(),
                order,
                mesh,
                shape,
            }
        }
    }
}
