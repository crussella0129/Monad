use monad_sdf::shape::Sphere;
use monad_sdf::path::{LinePath, HelixPath, SpiralPath};
use monad_sdf::transport::{order0, order1, order2, order3};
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
                48,
            );
            EigenformResult { name: "Sphere (Order 0)".into(), order: 0, mesh }
        }
        1 => {
            let path = LinePath::new(Vector3::zeros(), Vector3::new(0.0, 0.0, 30.0));
            // Scale clamps at 0.01 to avoid a degenerate tip singularity
            let shape = order1(path, 12.0, |t| (1.0 - t).max(0.01), 64);
            let mesh = extract_mesh(
                &shape,
                Vector3::new(-14.0, -14.0, -2.0),
                Vector3::new(14.0, 14.0, 32.0),
                80,
            );
            EigenformResult { name: "Cone (Order 1)".into(), order: 1, mesh }
        }
        2 => {
            let path = HelixPath::new(15.0, 8.0, 3.0);
            let shape = order2(path, 2.5, 96);
            let mesh = extract_mesh(
                &shape,
                Vector3::new(-20.0, -20.0, -4.0),
                Vector3::new(20.0, 20.0, 28.0),
                80,
            );
            EigenformResult { name: "Helix (Order 2)".into(), order: 2, mesh }
        }
        3 => {
            let path = SpiralPath::new(
                |t| 20.0 * (1.0 - t * 0.7),
                |t| 40.0 * t,
                2.0,
            );
            let shape = order3(path, 7.0, |t| 1.0 - 0.85 * t, |t| t * std::f64::consts::PI, 96);
            let mesh = extract_mesh(
                &shape,
                Vector3::new(-25.0, -25.0, -5.0),
                Vector3::new(25.0, 25.0, 45.0),
                80,
            );
            EigenformResult { name: "Horn (Order 3)".into(), order: 3, mesh }
        }
        _ => {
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
