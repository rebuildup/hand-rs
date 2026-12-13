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
        let cup = 0.24 * (s.angles[3][0] + s.angles[4][0]).max(0.);
        for d in 0..5 {
            let rest = REST[d].map(V::from_array);
            let [x, y, z] = s.angles[d];
            let m = Q::from_rotation_y(cup * [0., 0., 0., 0.37, 0.76][d]);
            let f = &mut fingers[d];
            f.joint[0] = (wrist * (m * rest[0]) + shift) * b.scale;
            if d == 0 {
                // Opposing the thumb and curling its MCP share the thenar workspace.
                // Roll off redundant excursions before the web folds onto itself.
                let onset = 0.66 - 0.21 * ease(0.0, 0.195, y) - 0.25 * ease(0.21, 0.32, y);
                let excess = (a.opposition - onset).max(0.);
                let o = a.opposition.min(onset) + 0.056 * (excess / 0.056).tanh();
                f.rot[0] = wrist
                    * Q::from_rotation_z(o * 0.54 + x)
                    * Q::from_rotation_y(-o * 1.08)
                    * Q::from_rotation_x(0.19 * o);
                f.rot[1] = f.rot[0] * Q::from_rotation_z(y) * Q::from_rotation_x(y * 0.34);
                f.rot[2] = f.rot[1] * Q::from_rotation_z(z);
            } else {
                let u = [0., -0.31, -0.06, 0.08, 0.34][d];
                let axis = Q::from_rotation_z(u);
                f.rot[0] = wrist
                    * m
                    * Q::from_rotation_z(u * (a.spread - x.max(0.) * 0.36))
                    * axis
                    * Q::from_rotation_x(x)
                    * axis.inverse();
                f.rot[1] = f.rot[0] * axis * Q::from_rotation_x(y) * axis.inverse();
                f.rot[2] = f.rot[1] * axis * Q::from_rotation_x(z) * axis.inverse();
            }
            for j in 0..3 {
                f.joint[j + 1] = f.joint[j] + f.rot[j] * (rest[j + 1] - rest[j]) * b.scale;
            }
        }
        Self {
            fingers,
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
        // Raised extensor paths, carried by the same wrist and digit transforms.
        let raw = p;
        let mut p = p;
        if p.z < 0. && p.y < 106. {
            let mut h = 0.;
            for r in REST.iter().skip(1) {
                let u = r[0][0];
                let x = u * (0.37 + 0.63 * p.y / 92.);
                h += (-((p.x - x) / 2.35).powi(2)).exp();
            }
            p.z -= h
                * ease(6., 35., p.y)
                * ease(102., 82., p.y)
                * ease(0., -9., p.z)
                * (0.65 + self.load.min(1.3) * 0.46);
        }
        let mut out = (trunk + self.wrist * (p - raw)) * b.scale;
        let base = out;
        for (d, &w) in weights.iter().enumerate() {
            if w < 0.00001 {
                continue;
            }
            let rest = REST[d].map(V::from_array);
            let f = self.fingers[d];
            let mut v = f.joint[0] + f.rot[0] * (p - rest[0]) * b.scale;
            for j in 1..3 {
                let along = (rest[j + 1] - rest[j - 1]).normalize();
                let dist = (p - rest[j]).dot(along);
                let h = if j == 1 { 10. } else { 7. };
                let blend = ease(-h, h, dist);
                let alt = f.joint[j] + f.rot[j] * (p - rest[j]) * b.scale;
                // Preserve cross-section at flexed joints by blending rotations about the hinge.
                if dist > -h && dist < h {
                    let rot = f.rot[j - 1].slerp(f.rot[j], blend);
                    let radial = p - rest[j] - along * dist;
                    let bulge = (1. - f.rot[j - 1].dot(f.rot[j]).abs()) * 4. * blend * (1. - blend);
                    v = f.joint[j] + rot * (p - rest[j] + radial * bulge * 0.24) * b.scale;
                } else if dist >= h {
                    v = alt;
                }
            }
            if w > 0.99999 {
                return v;
            }
            // Rotate partially attached tissue about the same joint.
            let center = f.joint[0];
            let relative = f.rot[0] * self.wrist.inverse();
            let arc = center + Q::IDENTITY.slerp(relative, w) * (base - center);
            let full = center + relative * (base - center);
            out += arc - base + (v - full) * w;
        }
        out
    }
}
