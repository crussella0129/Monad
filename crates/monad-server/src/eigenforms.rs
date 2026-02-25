use std::time::Instant;
use monad_sdf::shape::{Sdf, Sphere, HalfSpace, Intersection};
use monad_sdf::path::{LinePath, HelixPath, SpiralPath};
use monad_sdf::transport::{order0, order1, order2, order3};
use monad_sdf::mesh::{extract_mesh, TriangleMesh};
use nalgebra::Vector3;

pub struct EigenformResult {
    pub name: String,
    pub order: u8,
    pub mesh: TriangleMesh,
}

/// Benchmark SDF evaluation speed and choose optimal marching cubes resolution.
///
/// Evaluates the SDF on a small 10³ grid within the bounding box, measures
/// throughput, and selects a resolution that will complete mesh extraction
/// within the target time budget. Faster hardware automatically gets higher
/// resolution for better mesh quality.
fn auto_resolution(
    shape: &dyn Sdf,
    bbox_min: Vector3<f64>,
    bbox_max: Vector3<f64>,
    target_seconds: f64,
) -> usize {
    let bbox_size = bbox_max - bbox_min;
    let bench_res = 10usize;
    let n = bench_res * bench_res * bench_res;

    let start = Instant::now();
    for ix in 0..bench_res {
        for iy in 0..bench_res {
            for iz in 0..bench_res {
                let point = Vector3::new(
                    bbox_min.x + (ix as f64 / bench_res as f64) * bbox_size.x,
                    bbox_min.y + (iy as f64 / bench_res as f64) * bbox_size.y,
                    bbox_min.z + (iz as f64 / bench_res as f64) * bbox_size.z,
                );
                std::hint::black_box(shape.evaluate(point));
            }
        }
    }
    let elapsed = start.elapsed().as_secs_f64();

    if elapsed < 1e-9 {
        return 160;
    }

    let evals_per_sec = n as f64 / elapsed;

    // Marching cubes evaluates ~(res+1)³ grid points plus ~6 extra evaluations
    // per surface cell for central difference normals. Approximate total as
    // 1.5 × resolution³.
    let budget = evals_per_sec * target_seconds;
    let resolution = (budget / 1.5).cbrt() as usize;

    resolution.clamp(64, 200)
}

pub fn generate_eigenform(order: u8) -> EigenformResult {
    match order {
        0 => {
            let shape = order0(Sphere::new(Vector3::zeros(), 10.0));
            let bbox_min = Vector3::new(-12.0, -12.0, -12.0);
            let bbox_max = Vector3::new(12.0, 12.0, 12.0);
            let res = auto_resolution(&shape, bbox_min, bbox_max, 8.0);
            let mesh = extract_mesh(&shape, bbox_min, bbox_max, res);
            EigenformResult {
                name: format!("Sphere (Order 0) [{}³]", res),
                order: 0,
                mesh,
            }
        }
        1 => {
            let path = LinePath::new(Vector3::zeros(), Vector3::new(0.0, 0.0, 30.0));
            let cone = order1(path, 12.0, |t| 1.0 - t, 64);
            // Clip the hemispherical base cap at z=0 for a flat base.
            // HalfSpace normal (0,0,-1) with d=0 → SDF = -z → inside is z ≥ 0.
            let shape = Intersection::new(
                cone,
                HalfSpace::new(Vector3::new(0.0, 0.0, -1.0), 0.0),
            );
            let bbox_min = Vector3::new(-14.0, -14.0, -1.0);
            let bbox_max = Vector3::new(14.0, 14.0, 32.0);
            let res = auto_resolution(&shape, bbox_min, bbox_max, 8.0);
            let mesh = extract_mesh(&shape, bbox_min, bbox_max, res);
            EigenformResult {
                name: format!("Cone (Order 1) [{}³]", res),
                order: 1,
                mesh,
            }
        }
        2 => {
            let path = HelixPath::new(15.0, 8.0, 3.0);
            let shape = order2(path, 2.5, 96);
            let bbox_min = Vector3::new(-20.0, -20.0, -4.0);
            let bbox_max = Vector3::new(20.0, 20.0, 28.0);
            let res = auto_resolution(&shape, bbox_min, bbox_max, 8.0);
            let mesh = extract_mesh(&shape, bbox_min, bbox_max, res);
            EigenformResult {
                name: format!("Helix (Order 2) [{}³]", res),
                order: 2,
                mesh,
            }
        }
        3 => {
            let path = SpiralPath::new(
                |t| 20.0 * (1.0 - t * 0.7),
                |t| 40.0 * t,
                2.0,
            );
            let shape = order3(path, 7.0, |t| 1.0 - 0.85 * t, |t| t * std::f64::consts::PI, 96);
            // Horn extent: max at t=0 where spiral_r=20, tube_r=7 → 27.
            let bbox_min = Vector3::new(-29.0, -29.0, -9.0);
            let bbox_max = Vector3::new(29.0, 29.0, 49.0);
            let res = auto_resolution(&shape, bbox_min, bbox_max, 8.0);
            let mesh = extract_mesh(&shape, bbox_min, bbox_max, res);
            EigenformResult {
                name: format!("Horn (Order 3) [{}³]", res),
                order: 3,
                mesh,
            }
        }
        _ => {
            let shape = order0(Sphere::new(Vector3::zeros(), 5.0));
            let bbox_min = Vector3::new(-6.0, -6.0, -6.0);
            let bbox_max = Vector3::new(6.0, 6.0, 6.0);
            let res = auto_resolution(&shape, bbox_min, bbox_max, 8.0);
            let mesh = extract_mesh(&shape, bbox_min, bbox_max, res);
            EigenformResult { name: "Unknown".into(), order, mesh }
        }
    }
}
