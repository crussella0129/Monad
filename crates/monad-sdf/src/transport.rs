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

/// Compute the SDF for a rounded disc (a disc with spherical caps).
///
/// Given the 2D cross-section distance and the axial distance from the
/// cross-section plane, returns a proper distance value that smoothly
/// blends the radial and axial components. Each sample creates a disc
/// whose influence zone is bounded by the section radius, ensuring
/// adjacent discs overlap to form a continuous tube.
#[inline]
fn disc_sdf(d_cross: f64, local_z: f64) -> f64 {
    // Standard rounded-box distance formulation applied to a disc:
    // - Outside radially (d_cross > 0): Euclidean distance from disc edge
    // - Inside radially (d_cross < 0): linear blend of axial and radial
    let outside = d_cross.max(0.0);
    (outside * outside + local_z * local_z).sqrt() + d_cross.min(0.0)
}

/// Order 1: Rigid transport with scaling.
/// Circle of `section_radius` swept along path with `scale_fn(t)` applied uniformly.
/// Produces cones (scale linear), cylinders (scale constant), etc.
///
/// Each path sample creates a "rounded disc" of radius `section_radius * scale(t)`.
/// The swept surface is the union (min) of all discs.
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

                // Decompose offset into cross-section plane and axial components
                let local_x = offset.dot(&frame.normal);
                let local_y = offset.dot(&frame.binormal);
                let local_z = offset.dot(&frame.tangent);

                // Cross-section distance: how far from the scaled circle edge
                let radial = (local_x * local_x + local_y * local_y).sqrt();
                let d_cross = radial - section_radius * scale;

                // Combine into a rounded disc SDF
                let d = disc_sdf(d_cross, local_z);

                min_dist = min_dist.min(d);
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
    order1(path, section_radius, |_| 1.0, samples)
}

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

                // Decompose offset
                let local_x = offset.dot(&frame.normal);
                let local_y = offset.dot(&frame.binormal);
                let local_z = offset.dot(&frame.tangent);

                // Apply twist: rotate the local 2D coordinates
                let cos_tw = twist.cos();
                let sin_tw = twist.sin();
                let twisted_x = local_x * cos_tw - local_y * sin_tw;
                let twisted_y = local_x * sin_tw + local_y * cos_tw;

                // Cross-section distance with scale
                let radial = (twisted_x * twisted_x + twisted_y * twisted_y).sqrt();
                let d_cross = radial - section_radius * scale;

                // Combine into rounded disc SDF
                let d = disc_sdf(d_cross, local_z);

                min_dist = min_dist.min(d);
            }

            min_dist
        }),
    }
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
