//! Local, co-rotated rest edges for anchoring the web spaces and palm.
//! Neighbours share a correction (the closest rigid frame of each endpoint).
use crate::{surface::Vertex, Skeleton, Q, V};
use glam::DMat3;
pub(crate) struct Patch {
    index: usize,
    links: Vec<(usize, V, f64)>,
}
pub(crate) fn patches(vertices: &[Vertex], faces: &[[u32; 4]]) -> Vec<Patch> {
    let mut links = vec![vec![]; vertices.len()];
    for quad in faces {
        for (i, &a) in quad.iter().enumerate() {
            let u = a as usize;
            if !(-2.0..137.).contains(&vertices[u].p.y) {
                continue;
            }
            for k in [1, 2] {
                let j = quad[(i + k) % 4] as usize;
                let edge = vertices[u].p - vertices[j].p;
                let weight = if k == 1 { 1.0 } else { 0.5 } / edge.length().max(1.);
                links[u].push((j, edge, weight));
            }
        }
    }
    links
        .into_iter()
        .enumerate()
        .filter_map(|(index, links)| (!links.is_empty()).then_some(Patch { index, links }))
        .collect()
}
fn fit(c: DMat3, mut r: Q) -> Q {
    for _ in 0..3 {
        let frame = DMat3::from_quat(r);
        let w = frame.x_axis.cross(c.x_axis)
            + frame.y_axis.cross(c.y_axis)
            + frame.z_axis.cross(c.z_axis);
        let trace =
            frame.x_axis.dot(c.x_axis) + frame.y_axis.dot(c.y_axis) + frame.z_axis.dot(c.z_axis);
        r = (Q::from_xyzw(w.x, w.y, w.z, 1.25 * trace.abs() + 1e-10).normalize() * r).normalize();
    }
    r
}
pub(crate) fn relax(patches: &[Patch], p: &mut [V], rest: &[Vertex], s: &Skeleton) {
    let target = p.to_vec();
    let mut rot = vec![s.wrist; p.len()];
    for (r, v) in rot.iter_mut().zip(rest) {
        for (d, w) in v.weights.iter().enumerate() {
            if *w > 0.01 {
                *r = r.slerp(s.fingers[d].rot[0], *w);
            }
        }
    }
    for _ in 0..31 {
        for patch in patches {
            let i = patch.index;
            let mut c = DMat3::ZERO;
            for &(j, e, w) in &patch.links {
                let q = (p[i] - p[j]) * w;
                c += DMat3::from_cols(q * e.x, q * e.y, q * e.z);
            }
            rot[i] = fit(c, rot[i]);
        }
        for patch in patches {
            let i = patch.index;
            let mut sum = V::ZERO;
            let mut total = 0.;
            for &(j, e, w) in &patch.links {
                sum += w * (p[j] + (rot[i] * e + rot[j] * e) * (0.5 * s.body.size()));
                total += w;
            }
            let t = crate::ease(-2., 22., rest[i].p.y) * crate::ease(137., 116., rest[i].p.y);
            p[i] = target[i].lerp(sum / total, 0.965 * t);
        }
    }
}

/// Two diagonals give a consistent area measure for the predominantly
/// quadrilateral patches. Project only excessive local compression/stretch.
pub(crate) fn limit(faces: &[[u32; 4]], rest: &[Vertex], p: &mut [V], scale: f64) {
    for _ in 0..5 {
        for face in faces {
            let [a, b, c, d] = face.map(|i| i as usize);
            if rest[a].p.y < -29. {
                continue;
            }
            let u = p[c] - p[a];
            let v = p[d] - p[b];
            let original = (rest[c].p - rest[a].p)
                .cross(rest[d].p - rest[b].p)
                .length()
                * scale
                * scale;
            let normal = u.cross(v);
            let area = normal.length();
            let delta = area.clamp(0.68 * original, 1.46 * original) - area;
            if delta.abs() < 1e-9 {
                continue;
            }
            let n = normal.normalize_or_zero();
            let du = v.cross(n);
            let dv = n.cross(u);
            let factor = 0.46 * delta / (du.length_squared() + dv.length_squared() + 1e-10);
            p[c] += du * factor;
            p[a] -= du * factor;
            p[d] += dv * factor;
            p[b] -= dv * factor;
        }
    }
}
