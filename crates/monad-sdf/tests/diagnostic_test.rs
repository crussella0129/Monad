use nalgebra::Vector3;
use monad_sdf::shape::{Sdf, HalfSpace, Intersection};
use monad_sdf::path::LinePath;
use monad_sdf::transport::order1;

/// Central-difference numerical gradient of an SDF, returned as a normalized vector.
fn numerical_normal(shape: &dyn Sdf, point: Vector3<f64>, h: f64) -> Vector3<f64> {
    let dx = shape.evaluate(point + Vector3::new(h, 0.0, 0.0))
           - shape.evaluate(point - Vector3::new(h, 0.0, 0.0));
    let dy = shape.evaluate(point + Vector3::new(0.0, h, 0.0))
           - shape.evaluate(point - Vector3::new(0.0, h, 0.0));
    let dz = shape.evaluate(point + Vector3::new(0.0, 0.0, h))
           - shape.evaluate(point - Vector3::new(0.0, 0.0, h));
    let grad = Vector3::new(dx, dy, dz);
    let len = grad.norm();
    if len > 1e-12 { grad / len } else { grad }
}

#[test]
fn diagnose_cone_sdf() {
    // ── Build the cone exactly as eigenforms.rs does ──
    let path_capped = LinePath::new(Vector3::zeros(), Vector3::new(0.0, 0.0, 30.0));
    let cone_capped = order1(path_capped, 12.0, |t| 1.0 - t, 64);
    let shape = Intersection::new(cone_capped, HalfSpace::new(Vector3::new(0.0, 0.0, -1.0), 0.0));

    // Uncapped cone (no HalfSpace) for comparison
    let path_uncapped = LinePath::new(Vector3::zeros(), Vector3::new(0.0, 0.0, 30.0));
    let uncapped = order1(path_uncapped, 12.0, |t| 1.0 - t, 64);

    // ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    // Section 1: Base radial sweep at z=0
    // ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    println!("\n=== SECTION 1: Radial sweep at z=0 (base plane) ===");
    println!("{:<16} {:>14} {:>14}", "point", "sdf_capped", "sdf_uncapped");
    println!("{:-<16} {:-<14} {:-<14}", "", "", "");

    let radii = [10.0, 11.0, 11.5, 12.0, 12.5, 13.0, 14.0];
    for r in &radii {
        let p = Vector3::new(*r, 0.0, 0.0);
        let d_cap = shape.evaluate(p);
        let d_raw = uncapped.evaluate(p);
        println!("({:5.1}, 0, 0)     {:>14.6} {:>14.6}", r, d_cap, d_raw);
    }

    // ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    // Section 2: Vertical sweep at r=12, near the base edge
    // ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    println!("\n=== SECTION 2: Vertical sweep at r=12, varying z (base edge) ===");
    println!("{:<16} {:>14} {:>14}", "point", "sdf_capped", "sdf_uncapped");
    println!("{:-<16} {:-<14} {:-<14}", "", "", "");

    let zs = [-2.0, -1.0, -0.5, 0.0, 0.5, 1.0, 2.0];
    for z in &zs {
        let p = Vector3::new(12.0, 0.0, *z);
        let d_cap = shape.evaluate(p);
        let d_raw = uncapped.evaluate(p);
        println!("(12, 0, {:>5.1})    {:>14.6} {:>14.6}", z, d_cap, d_raw);
    }

    // ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    // Section 3: Radial sweep at z=15 (midpoint)
    // ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    println!("\n=== SECTION 3: Radial sweep at z=15 (midpoint) ===");
    println!("{:<16} {:>14}", "point", "sdf_capped");
    println!("{:-<16} {:-<14}", "", "");

    let mid_radii = [4.0, 5.0, 6.0, 7.0];
    for r in &mid_radii {
        let p = Vector3::new(*r, 0.0, 15.0);
        let d = shape.evaluate(p);
        println!("({:5.1}, 0, 15)    {:>14.6}", r, d);
    }

    // ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    // Section 4: Near the tip
    // ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    println!("\n=== SECTION 4: Near the tip ===");
    println!("{:<16} {:>14}", "point", "sdf_capped");
    println!("{:-<16} {:-<14}", "", "");

    let tips = [
        Vector3::new(0.0, 0.0, 29.0),
        Vector3::new(0.0, 0.0, 30.0),
        Vector3::new(0.0, 0.0, 31.0),
    ];
    for p in &tips {
        let d = shape.evaluate(*p);
        println!("(0, 0, {:>5.1})     {:>14.6}", p.z, d);
    }

    // ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    // Section 5: Normals via central differences (h=0.01)
    // ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    println!("\n=== SECTION 5: Numerical normals (h=0.01) ===");
    println!("{:<22} {:>10} {:>10} {:>10}  sdf", "point", "nx", "ny", "nz");
    println!("{:-<22} {:-<10} {:-<10} {:-<10}  {:-<3}", "", "", "", "", "");

    let h = 0.01;
    let normal_probes = [
        ("base edge (12,0,0.5)", Vector3::new(12.0, 0.0, 0.5)),
        ("mid surface (6,0,15)", Vector3::new(6.0, 0.0, 15.0)),
        ("near tip (0.5,0,29)",  Vector3::new(0.5, 0.0, 29.0)),
    ];

    for (label, p) in &normal_probes {
        let n = numerical_normal(&shape, *p, h);
        let d = shape.evaluate(*p);
        println!("{:<22} {:>10.6} {:>10.6} {:>10.6}  {:.6}", label, n.x, n.y, n.z, d);
    }

    // ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    // Section 6: HalfSpace contribution analysis
    // ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
    println!("\n=== SECTION 6: HalfSpace vs cone at z=0 base ===");
    println!("{:<16} {:>14} {:>14} {:>14}", "point", "cone_only", "halfspace", "intersection");
    println!("{:-<16} {:-<14} {:-<14} {:-<14}", "", "", "", "");

    let half = HalfSpace::new(Vector3::new(0.0, 0.0, -1.0), 0.0);
    for r in &radii {
        let p = Vector3::new(*r, 0.0, 0.0);
        let d_cone = uncapped.evaluate(p);
        let d_half = half.evaluate(p);
        let d_inter = d_cone.max(d_half); // manual intersection for clarity
        println!("({:5.1}, 0, 0)     {:>14.6} {:>14.6} {:>14.6}", r, d_cone, d_half, d_inter);
    }

    // Also check below z=0 to see capsule hemisphere extent
    println!("\n=== SECTION 7: Capsule hemisphere below z=0 (uncapped) ===");
    println!("{:<20} {:>14}", "point", "sdf_uncapped");
    println!("{:-<20} {:-<14}", "", "");

    let below_probes = [
        Vector3::new(0.0, 0.0, -1.0),
        Vector3::new(0.0, 0.0, -6.0),
        Vector3::new(0.0, 0.0, -12.0),
        Vector3::new(6.0, 0.0, -6.0),
        Vector3::new(11.0, 0.0, -1.0),
        Vector3::new(12.0, 0.0, -0.1),
    ];
    for p in &below_probes {
        let d = uncapped.evaluate(*p);
        println!("({:>5.1}, {:>3.0}, {:>6.1})   {:>14.6}", p.x, p.y, p.z, d);
    }

    println!("\n=== DIAGNOSTIC COMPLETE ===\n");
}
