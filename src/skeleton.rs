use crate::{ease, Body, State, Q, V};
/// Digit paths in the rest mesh: base, two hinges and terminal pad centre.
pub const REST: [[[f64; 3]; 4]; 5] = [
    [
        [25., 19., 10.],
        [57., 58., 18.],
        [77., 83., 25.],
        [86., 98., 26.],
    ],
    [
        [31., 91., 1.],
        [45., 137., 1.],
        [51., 161., 9.],
        [53., 175., 14.],
    ],
    [
        [10., 96., 0.],
        [14., 145., 0.],
        [16., 171., 7.],
        [17., 189., 14.],
    ],
    [
        [-12., 92., 2.],
        [-13., 136., 4.],
        [-12., 162., 14.],
        [-11., 178., 20.],
    ],
    [
        [-33., 84., 8.],
        [-46., 119., 13.],
        [-50., 140., 19.],
        [-51., 154., 21.],
    ],
];
#[derive(Clone, Copy, Debug, Default)]
pub struct Digit {
    pub joint: [V; 4],
    pub rot: [Q; 3],
}
#[derive(Clone, Debug)]
pub struct Skeleton {
    pub rays: [Q; 5],
    pub cup: f64,
    pub grasp: f64,
    pub opposition: f64,
    pub flexor: f64,
    pub extensor: f64,
    pub fingers: [Digit; 5],
    pub wrist: Q,
    pub flexion: f64,
    pub shift: V,
    pub roll: f64,
    pub body: Body,
    pub load: f64,
}
// A neutral axis with a straight tangent at each end. Its derivative is a
// unit vector; sections normal to the tangent are rigid, even at the extremes.
const HALF: f64 = 32.;
fn arc(angle: f64, distance: f64) -> V {
    let theta = angle * distance / (2. * HALF);
    let h = theta * 0.5;
    let length = distance
        * if h.abs() < 1e-6 {
            1. - h * h / 6.
        } else {
            h.sin() / h
        };
    V::new(0., length * h.cos() - HALF, length * h.sin())
}
fn arc_shift(angle: f64) -> V {
    arc(angle, 2. * HALF) - Q::from_rotation_x(angle) * V::Y * HALF
}
impl Skeleton {
    pub fn new(b: Body, s: &State) -> Self {
        let a = s.active;
        let roll = a.roll * 1.32;
        let wrist = Q::from_rotation_y(roll) * Q::from_rotation_x(a.wrist);
        let shift = Q::from_rotation_y(roll) * arc_shift(a.wrist);
        let mut fingers = [Digit::default(); 5];
        let cup = (0.52 * s.angles[4][0]
            + 0.29 * s.angles[3][0]
            + 0.17 * s.angles[2][0]
            + 0.15 * a.opposition)
            .clamp(0., 1.);
        let rays = std::array::from_fn(|d| crate::anatomy::ray(d, cup));
        for d in 0..5 {
            let rest = REST[d].map(V::from_array);
            let [x, y, z] = s.angles[d];
            let m = rays[d];
            let base = V::from_array(crate::anatomy::BASE[d]);
            let f = &mut fingers[d];
            f.joint[0] = (wrist * (base + m * (rest[0] - base)) + shift) * b.scale;
            if d == 0 {
                let o = a.opposition.clamp(0., 1.);
                f.joint[0] += wrist * crate::thumb::glide(o) * b.scale;
                // Recruit the saddle joint before local flexion. Continuous
                // caps avoid abruptly dropping opposition as MCP drive grows.
                let swing = (0.86 * o + 0.16 * y).clamp(0., 0.94);
                f.rot[0] = wrist * crate::thumb::basal_motion(swing, 0.19 * (x / 0.42).tanh());
                let mp = 0.68 * (y / 0.88).tanh();
                let ip = 0.92 * (z / 0.97).tanh();
                f.rot[1] = f.rot[0] * Q::from_axis_angle(crate::anatomy::hinge(0, 1), mp);
                f.rot[2] = f.rot[1] * Q::from_axis_angle(crate::anatomy::hinge(0, 2), ip);
            } else {
                let open = [0., -0.31, -0.06, 0.08, 0.34][d];
                let flexion = ease(0.0, 1.32, x);
                let yaw = open * (a.spread * (1. - 0.67 * flexion) - 0.54 * flexion);
                let mut parent = wrist * m * Q::from_rotation_z(yaw);
                for (j, theta) in [x, y, z].into_iter().enumerate() {
                    parent *= Q::from_axis_angle(crate::anatomy::hinge(d, j), theta);
                    f.rot[j] = parent;
                }
            }
            for j in 0..3 {
                f.joint[j + 1] = f.joint[j] + f.rot[j] * (rest[j + 1] - rest[j]) * b.scale;
            }
        }
        Self {
            fingers,
            rays,
            cup,
            grasp: 0.,
            opposition: a.opposition,
            flexor: s.tension.iter().map(|f| f[0]).sum::<f64>() / 16.,
            extensor: s.tension.iter().map(|f| f[1]).sum::<f64>() / 16.,
            wrist,
            shift,
            flexion: a.wrist,
            roll,
            body: b,
            load: s.tension.iter().flatten().sum::<f64>() / 35.,
        }
    }
    /// Map the structural frame before applying tendons, muscle and skin corrections.
    pub fn wrist_frame(&self, p: V) -> V {
        let root = Q::from_rotation_y(self.roll);
        if p.y <= -HALF {
            root * p
        } else if p.y < HALF {
            let distance = p.y + HALF;
            let cross = Q::from_rotation_x(self.flexion * distance / (2. * HALF));
            root * (arc(self.flexion, distance) + cross * V::new(p.x, 0., p.z))
        } else {
            self.wrist * p + self.shift
        }
    }
    pub fn map(&self, p: V, weights: &[f64; 5]) -> V {
        let b = self.body;
        if p.y < -HALF {
            let t = ease(-247., -HALF, p.y);
            let m = ease(-HALF, -154., p.y) * ease(-260., -196., p.y);
            let mut v = p;
            let u = m * (0.12 * b.build + 0.038 * self.load);
            v.x *= 1. + u;
            v.z *= 1. + u * (1. + 0.4 * (p.x * 0.13).sin());
            return Q::from_rotation_y(self.roll * t) * v * b.scale;
        }
        let trunk = self.wrist_frame(p);
        if p.y <= 6. {
            return trunk * b.scale;
        }
        let mut out = trunk * b.scale;
        if p.y > 25. && p.x < 10. && p.y < 130. {
            let mut shift = V::ZERO;
            let mut total = 0.;
            for d in 1..5 {
                let base = V::from_array(crate::anatomy::BASE[d]);
                let head = V::from_array(REST[d][0]);
                let center = base.lerp(head, ((p.y - base.y) / (head.y - base.y)).clamp(0., 1.));
                let weight = (-((p.x - center.x) / 15.).powi(2)).exp();
                total += weight;
                shift += weight * (self.rays[d] * (p - base) - (p - base));
            }
            out += self.wrist
                * shift
                * b.scale
                * (ease(25., 39., p.y) * ease(10., -8., p.x) / total.max(1e-7));
        }
        let base = out;
        for (d, &w) in weights.iter().enumerate() {
            let w = if d == 0 {
                crate::thumb::attachment(p, w)
            } else {
                w
            };
            if w < 0.00001 {
                continue;
            }
            let rest = REST[d].map(V::from_array);
            let f = self.fingers[d];
            let mut v = f.joint[0] + f.rot[0] * (p - rest[0]) * b.scale;
            for j in 1..3 {
                let along = (rest[j + 1] - rest[j - 1]).normalize();
                let dist = (p - rest[j]).dot(along);
                // Spread curvature over adjacent tissue on the inside of a tight fold.
                let h = if j == 1 {
                    10. + 9. * self.grasp
                } else {
                    7. + 6. * self.grasp
                };
                let blend = ease(-h, h, dist);
                let alt = f.joint[j] + f.rot[j] * (p - rest[j]) * b.scale;
                // Preserve cross-section at flexed joints by blending rotations about the hinge.
                if dist > -h && dist < h {
                    let rot = f.rot[j - 1].slerp(f.rot[j], blend);
                    let radial = p - rest[j] - along * dist;
                    let bulge = (1. - f.rot[j - 1].dot(f.rot[j]).abs()) * 4. * blend * (1. - blend);
                    let prev = f.joint[j] + f.rot[j - 1] * (p - rest[j]) * b.scale;
                    let target = f.joint[j] + rot * (p - rest[j] + radial * bulge * 0.24) * b.scale;
                    v = target + (v - prev) * self.grasp;
                } else if dist >= h {
                    v = alt;
                }
            }
            if w > 0.99999 {
                return v;
            }
            // Rotate partially attached tissue about the same joint.
            let center = f.joint[0];
            let anchor = if d == 0 {
                center - self.wrist * crate::thumb::glide(self.opposition) * b.scale
            } else {
                center
            };
            let relative = f.rot[0] * self.wrist.inverse();
            let arc = anchor.lerp(center, w) + Q::IDENTITY.slerp(relative, w) * (base - anchor);
            let full = center + relative * (base - anchor);
            out += arc - base + (v - full) * w;
        }
        out
    }
}
