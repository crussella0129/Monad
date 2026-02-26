use monad_sdf::path::{Path, HelixPath, SpiralPath};
use nalgebra::Vector3;
use std::f64::consts::PI;

/// Measure the maximum chord-arc deviation (sagitta) for a path
/// at a given number of samples. This is the geometric root cause
/// of "lumpy" capsule sweep surfaces.
fn max_sagitta(path: &dyn Path, samples: usize) -> f64 {
    let mut max_sag = 0.0f64;
    let midpoint_checks = 4; // check multiple midpoints per segment

    for i in 0..samples {
        let t0 = i as f64 / samples as f64;
        let t1 = (i + 1) as f64 / samples as f64;

        let p0 = path.point(t0);
        let p1 = path.point(t1);

        // Check midpoints along the true path vs the chord
        for j in 1..=midpoint_checks {
            let alpha = j as f64 / (midpoint_checks + 1) as f64;
            let t_mid = t0 + alpha * (t1 - t0);

            let true_point = path.point(t_mid);
            let chord_point = p0 + (p1 - p0) * alpha;

            let deviation = (true_point - chord_point).norm();
            max_sag = max_sag.max(deviation);
        }
    }

    max_sag
}

/// Measure the chord length statistics for a path.
fn chord_stats(path: &dyn Path, samples: usize) -> (f64, f64) {
    let mut max_len = 0.0f64;
    let mut total_len = 0.0f64;

    for i in 0..samples {
        let t0 = i as f64 / samples as f64;
        let t1 = (i + 1) as f64 / samples as f64;
        let len = (path.point(t1) - path.point(t0)).norm();
        max_len = max_len.max(len);
        total_len += len;
    }

    (max_len, total_len)
}

#[test]
fn diagnose_helix_lumps() {
    let path = HelixPath::new(15.0, 8.0, 3.0);
    let tube_radius = 2.5;

    println!("\n=== HELIX LUMP DIAGNOSTIC ===");
    println!("Helix: radius=15, pitch=8, turns=3, tube_r={}", tube_radius);
    println!("{:<10} {:>12} {:>12} {:>12} {:>12}",
        "Samples", "MaxChord", "MaxSagitta", "Sag/TubeR", "PathLen");

    for &samples in &[64, 96, 128, 192, 256, 384, 512] {
        let sag = max_sagitta(&path, samples);
        let (max_chord, total_len) = chord_stats(&path, samples);
        let ratio = sag / tube_radius;
        println!("{:<10} {:>12.4} {:>12.4} {:>12.4} {:>12.1}",
            samples, max_chord, sag, ratio, total_len);
    }
}

#[test]
fn diagnose_horn_lumps() {
    let path = SpiralPath::new(
        |t| 20.0 * (1.0 - t * 0.7),
        |t| 40.0 * t,
        2.0,
    );
    let tube_radius = 7.0;

    println!("\n=== HORN LUMP DIAGNOSTIC ===");
    println!("Spiral: r=20*(1-0.7t), h=40t, turns=2, tube_r={}", tube_radius);
    println!("{:<10} {:>12} {:>12} {:>12} {:>12}",
        "Samples", "MaxChord", "MaxSagitta", "Sag/TubeR", "PathLen");

    for &samples in &[64, 96, 128, 192, 256, 384, 512] {
        let sag = max_sagitta(&path, samples);
        let (max_chord, total_len) = chord_stats(&path, samples);
        let ratio = sag / tube_radius;
        println!("{:<10} {:>12.4} {:>12.4} {:>12.4} {:>12.1}",
            samples, max_chord, sag, ratio, total_len);
    }

    // Also show how the sagitta compares to expected voxel size
    println!("\n--- Voxel size reference (58-unit bbox) ---");
    for &res in &[80, 100, 128, 160] {
        println!("  Resolution {}: voxel = {:.3}", res, 58.0 / res as f64);
    }
}
