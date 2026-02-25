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
