//! Subdivide before displacing skin; shared rendering geometry for WASM and film.
//! The local change in length is measured from the actual deformed cage.
use crate::{ease, skeleton::REST, Surface, V};
use glam::DVec4 as P;
use std::collections::HashMap;

struct Level {
    quads: Vec<[u32; 4]>,
    edges: Vec<[usize; 4]>,
    degree: Vec<f64>,
}
impl Level {
    fn new(quads: &[[u32; 4]], count: usize) -> (Self, Vec<[u32; 4]>) {
        let mut degree = vec![0.; count];
        let mut edges = Vec::<[usize; 4]>::new();
        let mut ids = HashMap::new();
        let mut next = Vec::new();
        for (i, f) in quads.iter().enumerate() {
            let c = count + i;
            let mut e = [0; 4];
            for j in 0..4 {
                let (a, b) = (f[j] as usize, f[(j + 1) % 4] as usize);
                degree[a] += 1.;
                let id = *ids.entry((a.min(b), a.max(b))).or_insert_with(|| {
                    edges.push([a, b, c, 0]);
                    edges.len() - 1
                });
                edges[id][3] = c;
                e[j] = (count + quads.len() + id) as u32;
            }
            for j in 0..4 {
                next.push([f[j], e[j], c as u32, e[(j + 3) % 4]]);
            }
        }
        (
            Self {
                quads: quads.to_vec(),
                degree,
                edges,
            },
            next,
        )
    }
    fn apply(&self, v: &[P]) -> Vec<P> {
        let n = v.len();
        let mut out = vec![P::ZERO; n];
        for f in &self.quads {
            let [a, b, c, d] = f.map(|i| v[i as usize]);
            let mid = (a + b + c + d) * 0.25;
            out.push(mid);
            for j in 0..4 {
                out[f[j] as usize] += mid + v[f[(j + 1) % 4] as usize];
            }
        }
        for (i, &k) in self.degree.iter().enumerate() {
            out[i] = v[i] * (1. - 2. / k) + out[i] / (k * k);
        }
        for &[a, b, c, d] in &self.edges {
            out.push((v[a] + v[b] + out[c] + out[d]) * 0.25);
        }
        out
    }
}
fn normals(faces: &[[u32; 4]], p: &[P]) -> Vec<V> {
    let mut n = vec![V::ZERO; p.len()];
    for f in faces {
        let [a, b, c, d] = f.map(|i| p[i as usize].truncate());
        let r = (c - a).cross(d - b);
        for &i in f {
            n[i as usize] += r;
        }
    }
    n
}
#[derive(Default, Copy, Clone)]
struct Fold {
    fixed: f64,
    inside: f64,
    outside: f64,
    thenar: f64,
}
fn trench(t: f64, w: f64) -> f64 {
    let a = t / w;
    if a.abs() > 4. {
        return 0.;
    }
    -(-a * a).exp() + 0.29 * (-((a.abs() - 1.57) / 0.91).powi(2)).exp()
}
fn map(p: V, n: V) -> Fold {
    let mut f = Fold::default();
    let (x, y) = (p.x, p.y);
    if y < -18. {
        return f;
    }
    let palm = ease(0.24, 0.83, n.z);
    if y < 108. {
        let wrist =
            trench(y + 0.055 * x + 0.003 * x * x - 4., 1.65) + 0.48 * trench(y + 0.1 * x + 2., 1.4);
        let cross = trench(y - 78. + 0.19 * x + 0.006 * x * x, 1.28)
            * ease(20., 3., x)
            * ease(-44., -30., x);
        let mid = trench(y - 62. - 0.34 * x + 0.003 * x * x, 1.38)
            * ease(-34., -14., x)
            * ease(39., 28., x);
        let t = crate::thumb::line_distance(x, y);
        let edge = ease(6., 23., y) * ease(84., 65., y) * palm;
        f.thenar = edge
            * (trench(t, 1.34)
                + 0.32 * trench(t + 3.6 + 0.027 * (y - 42.), 1.05) * ease(20., 48., y));
        f.fixed += 0.19 * f.thenar;
        let shape = palm * (0.54 * wrist + 0.74 * cross + 0.65 * mid);
        f.fixed += 0.45 * shape;
        f.inside += 0.55 * shape;
    }
    if y < 38. {
        return f;
    }
    for (digit, path) in REST.iter().enumerate() {
        let r = path.map(V::from_array);
        for j in 0..3 {
            if j == 0 && digit == 0 {
                continue;
            }
            let v = p - r[j];
            if v.length_squared() > 450. {
                continue;
            }
            let axis = (r[j + 1] - r[j.saturating_sub(1)]).normalize();
            let side = crate::anatomy::hinge(digit, j);
            let u = v.dot(side);
            let depth = n.dot(side.cross(axis));
            let t = v.dot(axis) + 0.012 * u * u + 0.09 * (u * 0.9 + digit as f64).sin();
            let width = [10.5, 9.5, 8.][j] * if digit == 4 { 0.86 } else { 1. };
            let taper = ease(width, 0.46 * width, u.abs());
            let a = taper * ease(0.14, 0.84, depth) * ease(18., 10., v.dot(side.cross(axis)).abs());
            let b = taper * ease(-0.16, -0.78, depth);
            let shift = if j == 0 { 10.2 } else { 0.95 };
            let crease = trench(t - shift - 0.08 * u, 1.18)
                + 0.46 * trench(t - shift + 3.1 + 0.10 * u, 0.96);
            let ridge = trench(t - 0.052 * u, 0.99)
                + 0.73 * trench(t + 2.55 + 0.11 * u, 0.86)
                + 0.65 * trench(t - 2.7 - 0.135 * u, 0.98);
            f.fixed += a * 0.165 * crease + b * 0.045 * ridge;
            f.inside += a * 0.53 * crease;
            f.outside += b * 0.27 * ridge;
        }
    }
    {
        for (o, u, w, rx, ry) in NAILS {
            let delta = p - V::from_array(o);
            if delta.length_squared() > 280. {
                continue;
            }
            let axis = V::from_array(u).normalize();
            let lateral = V::from_array(w).cross(axis).normalize();
            let up = axis.cross(lateral);
            let h = delta.dot(axis) / ry;
            let across = delta.dot(lateral).abs() / rx;
            let d = (0.94 - across)
                .min(0.94 - h - 0.36 * across.powi(4))
                .min(0.96 + h - 0.4 * across * across);
            f.fixed += ease(0.23, 0.84, n.dot(up))
                * (0.29 * trench(d, 0.112) + 0.24 * ease(-0.03, 0.19, d));
        }
    }
    f
}

pub struct FineSkin {
    levels: Vec<Level>,
    pub faces: Vec<[u32; 4]>,
    pub material: Vec<[f32; 4]>,
    folds: Vec<Fold>,
    rest: Vec<V>,
}
impl FineSkin {
    pub fn new(skin: &Surface, depth: usize) -> Self {
        assert!((1..=3).contains(&depth));
        let mut levels = Vec::new();
        let mut faces = skin.faces.clone();
        let rest: Vec<_> = skin.rest.iter().map(|v| v.p).collect();
        let mut p: Vec<_> = rest.iter().map(|v| v.extend(0.)).collect();
        for _ in 0..depth {
            let (step, f) = Level::new(&faces, p.len());
            p = step.apply(&p);
            faces = f;
            levels.push(step);
        }
        let n = normals(&faces, &p);
        let mut material = Vec::new();
        let mut folds = Vec::new();
        for (v, m) in p.iter().zip(n) {
            let normal = m.normalize_or_zero();
            let point = v.truncate();
            material.push(
                point
                    .extend((0.5 + 1.65 * normal.z).clamp(0., 1.))
                    .as_vec4()
                    .to_array(),
            );
            folds.push(map(point, normal));
        }
        Self {
            levels,
            faces,
            material,
            folds,
            rest,
        }
    }
    pub fn deform(&self, cage: &[V], strength: f64, scale: f64) -> Vec<[f32; 3]> {
        self.pose(cage, strength, scale, 0.)
    }
    pub fn pose(&self, cage: &[V], strength: f64, scale: f64, opposition: f64) -> Vec<[f32; 3]> {
        assert_eq!(cage.len(), self.rest.len());
        let mut p: Vec<_> = cage.iter().map(|v| v.extend(0.)).collect();
        let mut total = vec![0.; cage.len()];
        for &[i, j, _, _] in &self.levels[0].edges {
            let r = self.rest[i] - self.rest[j];
            let dir = r.normalize_or_zero();
            let first = self.rest[i];
            let thumb = ease(-10., 4., crate::thumb::line_distance(first.x, first.y))
                * ease(90., 62., first.y);
            let w = 0.12 + (1. - thumb) * dir.y.powi(2) + thumb * dir.x.powi(2);
            let strain = 1. - cage[i].distance(cage[j]) / (scale * r.length());
            for k in [i, j] {
                p[k].w += w * strain;
                total[k] += w;
            }
        }
        for (q, w) in p.iter_mut().zip(total) {
            q.w /= w;
        }
        for level in &self.levels {
            p = level.apply(&p);
        }
        let normal = normals(&self.faces, &p);
        p.iter()
            .zip(normal)
            .zip(&self.folds)
            .map(|((q, n), f)| {
                let h = f.fixed
                    + strength
                        * (f.thenar * (0.52 * opposition + 0.35 * ease(-0.04, 0.20, q.w))
                            + f.inside * ease(-0.035, 0.26, q.w)
                            + f.outside * ease(-0.25, 0.08, q.w));
                (q.truncate() + scale * n.normalize_or_zero() * h)
                    .as_vec3()
                    .to_array()
            })
            .collect()
    }
}
type Nail = ([f64; 3], [f64; 3], [f64; 3], f64, f64);
const NAILS: [Nail; 5] = [
    (
        [82.0, 92.3, 26.2],
        [0.55, 0.83, 0.07],
        [0.83, -0.55, -0.13],
        6.65,
        7.65,
    ),
    (
        [52.2, 171.0, 12.7],
        [0.105, 0.913, 0.394],
        [-0.02, 0.4, -0.92],
        5.3,
        6.55,
    ),
    (
        [17.6, 185.7, 14.0],
        [0.04, 0.926, 0.38],
        [-0.04, 0.4, -0.92],
        5.55,
        7.0,
    ),
    (
        [-12.8, 174.8, 19.8],
        [0.031, 0.9, 0.44],
        [-0.12, 0.44, -0.9],
        5.09,
        6.76,
    ),
    (
        [-49.6, 149.0, 20.5],
        [-0.106, 0.91, 0.4],
        [0.18, 0.4, -0.91],
        4.13,
        5.28,
    ),
];
