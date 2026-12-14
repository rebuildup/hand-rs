//! Contact on the *rendered* polygons. A shared tangent half-space per
//! quad also keeps triangle interiors clear of the shaft, including its ends.
use crate::{ease, pen::Contact, V};

/// Lengths in millimetres. A capsule encloses the complete tapered profile.
/// The 12 micrometre guard accommodates f32 conversion and interpolation noise.
pub const GUARD: f64 = 0.012;
pub fn fit(faces: &[[u32; 4]], points: &mut [[f32; 3]], center: V, axis: V, loads: &[Contact; 3]) {
    let u = axis.normalize();
    let radial = |v: V| v - u * v.dot(u).clamp(-70., 73.);
    let at = |v: [f32; 3]| glam::Vec3::from(v).as_dvec3() - center;
    let put = |v: V| (v + center).as_vec3().to_array();
    // Depress the contact patch and spread some of the pulp laterally. The
    // annular correction is deliberately suppressed near the opposing finger.
    let mut nearby = vec![false; points.len()];
    for (pt, near) in points.iter_mut().zip(&mut nearby) {
        let mut v = at(*pt);
        let r = radial(v);
        let d2 = r.length_squared();
        *near = d2 < 144.;
        if !*near {
            continue;
        }
        for hit in loads {
            if hit.compression <= 0. {
                continue;
            }
            let delta = v - (hit.point - center);
            let normal = radial(hit.point - center).normalize_or_zero();
            let depth = delta.dot(normal);
            if depth < -1. || depth > 6. {
                continue;
            }
            let side = delta - depth * normal;
            let width = side.length();
            if width > 8. {
                continue;
            }
            let pressure = hit.compression.min(1.1) * ease(6., 2., depth);
            let footprint = (hit.area / std::f64::consts::PI).sqrt();
            let rim = ease(0.4, 3.8, width) * ease(8., 4., width);
            let press = ease(footprint + 2.5, 0., width);
            v += pressure * (side * 0.055 * rim - normal * (0.57 * press + 0.12 * rim));
        }
        *pt = put(v);
    }
    // If all four vertices lie outside a common supporting plane, every
    // convex combination of them does too. Revisit shared vertices after
    // neighbouring patches move. This is a skin correction, not a bone IK.
    let active: Vec<_> = faces
        .iter()
        .filter(|f| f.iter().any(|&k| nearby[k as usize]))
        .collect();
    for _ in 0..5 {
        let mut worst = 0_f64;
        for face in &active {
            let [a, b, c, d] = face.map(|k| at(points[k as usize]));
            let n = radial((a + b + c + d) * 0.25).normalize_or_zero();
            let along = n.dot(u);
            let threshold = 5. + GUARD + (73. * along).max(-70. * along);
            for &k in face.iter() {
                let x = &mut points[k as usize];
                let v = at(*x);
                let gap = threshold - v.dot(n);
                if gap > 1e-6 {
                    worst = worst.max(gap);
                    *x = put(v + n * gap);
                }
            }
        }
        if worst < 0.00002 {
            break;
        }
    }
}
