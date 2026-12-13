//! Landmark and line-of-action model. Lengths in mm in the bind frame.
use crate::{ease, skeleton::REST, surface::Vertex, Skeleton, Q, V};
/// Carpometacarpal centres in digit order, including trapezium for the thumb.
pub const BASE: [[f64; 3]; 5] = [
    [25., 19., 10.],
    [15., 30., -4.],
    [3., 30., -5.],
    [-9., 28., -3.],
    [-20., 25., 1.],
];

pub fn hinge(d: usize, j: usize) -> V {
    let chain = REST[d].map(V::from_array);
    let dir = (chain[j + 1] - chain[j]).normalize();
    let normal = if d == 0 {
        V::new(-0.76, 0.64, 0.1)
    } else {
        V::new([0., 0.095, 0.04, -0.10, -0.21][d], 0., 1.)
    };
    dir.cross(normal).normalize()
}
pub fn ray(d: usize, cup: f64) -> Q {
    let h = V::new(1., [0., 0.05, 0., 0.46, 0.67][d], 0.).normalize();
    let a = cup * [0., 0.018, 0., 0.105, 0.207][d];
    Q::from_axis_angle(h, a) * Q::from_rotation_y(a * 0.62)
}
fn bell(delta: f64, s: f64) -> f64 {
    (-(delta / s).powi(2)).exp()
}
pub fn landmarks(s: &Skeleton, rest: &[Vertex], points: &mut [V]) {
    let envelope = include_bytes!("../assets/envelope.bin").as_chunks::<12>().0;
    assert_eq!(rest.len(), envelope.len());
    for ((p, vertex), sample) in points.iter_mut().zip(rest).zip(envelope) {
        let [flex, ext, intrinsic] = sample
            .as_chunks::<4>()
            .0
            .first_chunk::<3>()
            .unwrap()
            .map(|a| f32::from_le_bytes(a) as f64);
        let r = vertex.p;
        let b = s.body.size();
        if r.y < -26. {
            let roll = Q::from_rotation_y(s.roll * ease(-247., -32., r.y));
            let along = bell(r.y, 120.) * ease(-26., -74., r.y);
            let radial = V::new(r.x - 2., 0., r.z + 4.).normalize_or_zero();
            let tension = flex * s.flexor + ext * s.extensor;
            *p += roll * radial * b * along * (2.8 * tension + 0.92 * (flex + ext - 0.6));
            continue;
        }
        if r.y < 8. || r.y > 120. {
            continue;
        }
        let back = ease(3., -7., r.z);
        let mut lift = 0.;
        let support =
            intrinsic * (s.cup + 0.65 * s.opposition) * ease(6., 25., r.y) * ease(93., 65., r.y);
        *p += s.wrist * V::Z * b * support * (1.7 * ease(2., 12., r.z) - 0.55 * back);
        for (d, chain) in REST.iter().enumerate().skip(1) {
            let head = V::from_array(chain[0]);
            let base = V::from_array(BASE[d]);
            let t = ((r.y - base.y) / (head.y - base.y)).clamp(0., 1.);
            let x = base.lerp(head, t).x;
            let u = r.x - x;
            let y = r.y - head.y;
            let activation = s.fingers[d].rot[0]
                .angle_between(s.wrist * s.rays[d])
                .min(1.5);
            let knuckle = bell(u, 6.7) * bell(y, 7.8);
            let tendon = bell(u, 3.0) * bell(y + 21., 27.);
            // Skin under tension wraps over the head; the soft tissue alongside recedes.
            lift += (1.4 + 3.1 * activation) * knuckle + (1.22 + 0.86 * s.extensor) * tendon
                - 1.9 * bell(u.abs() - 9.7, 4.3) * bell(y + 3., 17.) * (0.6 + 0.6 * activation);
        }
        let thenar = crate::thumb::raised(r, s.opposition);
        *p += b * (s.wrist * thenar);
        let hypothenar = bell(r.x + 26., 10.) * bell(r.y - 49., 23.) * (0.9 + 1.6 * s.cup);
        let hollow = bell(r.x, 17.) * bell(r.y - 60., 23.) * (2.4 + 3.4 * s.cup);
        let inter = bell(r.x - 36., 10.) * bell(r.y - 62., 17.) * s.opposition * 3.;
        *p += s.wrist
            * V::Z
            * b
            * (ease(5., 17., r.z) * (hypothenar - hollow) - back * (lift + inter));
    }
}

/// Approximate moment arms in mm. FDS terminates at the middle phalanx.
/// Intrinsics flex the MCP while tensioning the extensor hood at PIP and DIP.
pub const FDP: [f64; 3] = [10., 8., 5.];
pub const FDS: [f64; 3] = [9., 8., 0.];
pub const EXTENSOR: [f64; 3] = [-9.5, -7.5, -4.8];
pub const INTRINSIC: [f64; 3] = [6.5, -3.7, -2.4];
#[derive(Clone, Copy, Debug, Default)]
pub struct Tendons {
    pub deep: f64,
    pub superficial: f64,
    pub extensor: f64,
    pub intrinsic: f64,
}
impl Tendons {
    pub fn torque(self, j: usize) -> f64 {
        FDP[j] * self.deep
            + FDS[j] * self.superficial
            + EXTENSOR[j] * self.extensor
            + INTRINSIC[j] * self.intrinsic
    }
    pub fn force(angles: [f64; 3], curl: f64, wrist: f64, effort: f64, strength: f64) -> Self {
        let length = |arms: [f64; 3]| arms.iter().zip(angles).map(|(m, x)| m * x).sum::<f64>();
        let gain = 0.27 + 0.11 * effort;
        let preload = 0.6 + 1.8 * effort.max(0.);
        let f = |stretch: f64| strength * (preload + gain * stretch).max(0.);
        let deep = 0.69 * f(24. * curl - length(FDP) - 13. * wrist);
        let superficial = 0.34 * f(20. * curl - length(FDS) - 11.5 * wrist);
        let extensor = f(-23. * curl - length(EXTENSOR) + 12.4 * wrist);
        let intrinsic = strength * (0.28 * effort + 0.22 * curl - 0.08 * length(INTRINSIC)).max(0.);
        Self {
            deep,
            superficial,
            extensor,
            intrinsic,
        }
    }
}

/// Inspection geometry uses the same articulated frames as the skin.
/// Segment kinds: 0 bone, 1 deep, 2 superficial, 3 extensor, 4 intrinsic.
/// Each segment is [kind, radius, start.xyz, end.xyz] in mm.
pub fn segments(s: &Skeleton) -> Vec<[f32; 8]> {
    let mut lines = Vec::new();
    let b = s.body.size();
    let mut add = |kind: u8, r: f64, a: V, z: V| {
        if a.distance_squared(z) > 1e-6 {
            lines.push([
                kind as f32,
                (b * r) as f32,
                a.x as f32,
                a.y as f32,
                a.z as f32,
                z.x as f32,
                z.y as f32,
                z.z as f32,
            ])
        }
    };
    let carrier = |p: V| s.map(p, &[0.; 5]);
    let wrist = |p: V| s.wrist_frame(p) * b;
    for x in [-14., 14.] {
        add(
            0,
            7.5,
            carrier(V::new(x, -251., -5.)),
            carrier(V::new(x, -13., -2.)),
        );
    }
    for row in [0., 1.] {
        for x in [-18., -6., 6., 18.] {
            add(
                0,
                6.7,
                wrist(V::new(x, row * 13., 0.)),
                wrist(V::new(x, row * 13. + 11., -1.)),
            );
        }
    }
    for (d, f) in s.fingers.iter().enumerate() {
        let base = wrist(V::from_array(BASE[d]));
        let factor = if d == 4 {
            0.81
        } else if d == 0 {
            1.11
        } else {
            1.
        };
        let root = if d == 0 { 1 } else { 0 };
        add(0, 5.9 * factor, base, f.joint[0]);
        for j in 0..3 {
            add(0, [5.4, 4.4, 3.4][j] * factor, f.joint[j], f.joint[j + 1]);
        }
        let palm = if d == 0 {
            V::new(-0.76, 0.64, 0.1).normalize()
        } else {
            V::Z
        };
        let x = BASE[d][0] * 0.60;
        for kind in 1..=3 {
            if d == 0 && kind == 2 {
                continue;
            }
            let side = if kind == 3 { -1. } else { 1. };
            let depth = if kind == 2 { 12. } else { 9. * side };
            let source = carrier(V::new(x, -233., depth));
            let belly = carrier(V::new(x, -121., depth * 1.41));
            let tunnel = wrist(V::new(x, 0., depth));
            add(kind, 3.0, source, belly);
            add(kind, 1.95, belly, tunnel);
            let mut point = tunnel;
            let insertion = if kind == 2 { 1 } else { 2 };
            for j in root..=insertion {
                let q = if j == 0 {
                    s.wrist * s.rays[d]
                } else {
                    f.rot[j - 1]
                };
                let standoff = ([7.9, 6.7, 5.4][j] + if kind == 2 { 1.65 } else { 0. }) * factor;
                let guide = f.joint[j] + q * palm * (b * side * standoff);
                add(kind, 1.03, point, guide);
                let return_point = f.joint[j] + f.rot[j] * palm * (b * side * standoff);
                add(kind, 1.03, guide, return_point);
                point = return_point;
            }
            let tip = f.joint[insertion]
                .lerp(f.joint[insertion + 1], if kind == 2 { 0.67 } else { 0.37 })
                + f.rot[insertion] * palm * b * (side * factor * 3.7);
            add(kind, 0.93, point, tip);
        }
        if d == 0 {
            add(
                4,
                5.2,
                wrist(V::new(14., 12., 12.)),
                f.joint[1] + s.wrist * V::Z * (5. * b),
            );
        } else {
            let lateral = if d == 1 { 1. } else { -1. };
            let origin = base.lerp(f.joint[0], 0.28) + s.wrist * V::X * (6. * b * lateral);
            let hood = f.joint[0].lerp(f.joint[1], 0.14) + f.rot[0] * V::X * (6. * b * lateral);
            add(4, 3.6, origin, hood);
            add(4, 1.05, hood, f.joint[1] - f.rot[0] * V::Z * (5.5 * b));
        }
    }
    lines
}

/// Sculpt the phalangeal shafts in material coordinates. Avoid changing the
/// nail seat or the distal contact patch. The head is wider than the shaft;
/// the extensor side is shallow, the palmar pads retain their thickness.
pub fn contour(vertex: &Vertex) -> V {
    let p = vertex.p;
    let d = (0..5)
        .max_by(|&i, &j| vertex.weights[i].total_cmp(&vertex.weights[j]))
        .unwrap();
    let w = ease(0.72, 0.998, vertex.weights[d]);
    if w == 0. {
        return p;
    }
    let a = REST[d].map(V::from_array);
    let span = (a[2] - a[0]).normalize();
    let x = (p - a[1]).dot(span);
    let l = (a[2] - a[1]).dot(span);
    let first = if d == 0 { 14. } else { 31. };
    let weight = w * ease(-first, -first + 14., x) * ease(l + 2., l - 5., x);
    if weight == 0. {
        return p;
    }
    let normal = if d == 0 {
        V::new(-0.76, 0.64, 0.1)
    } else {
        V::Z
    };
    let side = span.cross(normal).normalize();
    let palm = side.cross(span).normalize();
    let q = if x < 0. { a[0] } else { a[2] } - a[1];
    let offset = p - a[1] - q * (x / q.dot(span));
    let (u, z) = (offset.dot(side), offset.dot(palm));
    if d == 0 {
        let volume = bell(x - 6., 18.) * ease(32., 18., x);
        let thickness = side * (0.046 * u) + palm * (0.060 * z + 0.78 * ease(0., 8., z));
        return p + weight * volume * thickness;
    }
    let head = bell(x, 8.0);
    let distal = bell(x - l, 5.);
    let shaft = (1. - head) * (1. - distal);
    let width = if d == 1 { 0.115 } else { 0.082 };
    let lateral = -width * shaft * u - 0.038 * head * u;
    let dorsal = ease(1., -5., z);
    let plane = -z * (0.099 + 0.051 * shaft) * dorsal;
    let ridge = -dorsal * (0.76 * bell(u, 2.45) + 0.86 * head * bell(u, 5.4));
    let pad = -z * ease(1., 6., z) * (0.067 * shaft + 0.115 * bell(x - 1.4, 2.7));
    p + weight * (side * lateral + palm * (plane + ridge + pad))
}
