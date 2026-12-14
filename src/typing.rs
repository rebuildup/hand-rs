//! Paired hand poses in keyboard coordinates. +Y is away from the typist.
use crate::{
    anatomy::hinge, ease, folds::FineSkin, skeleton::REST, Body, Skeleton, State, Surface, Q, V,
};

pub const TEXT: &str = "hello world; fast keys";
pub const DURATION: f64 = 5.0;
pub const PITCH: f64 = 19.;
pub const TRAVEL: f64 = 3.6;
pub const REST_HEIGHT: f64 = 13.45;
#[derive(Clone, Copy, Debug)]
pub struct Key {
    pub code: u8,
    pub center: V,
    pub width: f64,
    pub depth: f64,
}
pub fn keyboard() -> Vec<Key> {
    let mut keys = Vec::new();
    for (row, letters, start) in [
        (2, b"1234567890-=".as_slice(), -5.0),
        (1, b"qwertyuiop[]", -4.75),
        (0, b"asdfghjkl;'", -4.5),
        (-1, b"zxcvbnm,./", -4.0),
    ] {
        for (i, &code) in letters.iter().enumerate() {
            keys.push(Key {
                code,
                center: PITCH * V::new(start + i as f64, row as f64, 0.),
                width: 17.,
                depth: 0.,
            });
        }
    }
    for (x, y, size, code) in [
        (-6., 2., 1., 1),
        (7.5, 2., 2., 2),
        (-6., 1., 1.5, 3),
        (7.5, 1., 1.5, 4),
        (-5.875, 0., 1.75, 5),
        (7.375, 0., 2.75, 6),
        (-5.625, -1., 2.25, 7),
        (7.125, -1., 3.25, 7),
        (-6.125, -2., 1.25, 8),
        (-4.875, -2., 1.25, 9),
        (-3.625, -2., 1.25, 10),
        (0.125, -2., 6.25, 32),
        (3.875, -2., 1.25, 10),
        (5.125, -2., 1.25, 9),
        (6.375, -2., 1.25, 11),
        (7.625, -2., 1.25, 8),
    ] {
        keys.push(Key {
            code,
            center: PITCH * V::new(x, y, 0.),
            width: size * PITCH - 2.,
            depth: 0.,
        });
    }
    keys
}
#[derive(Clone, Copy, Debug)]
pub struct Strike {
    pub time: f64,
    pub key: usize,
    pub side: usize,
    pub digit: usize,
}
pub fn score(keys: &[Key]) -> Vec<Strike> {
    let mut t = 0.18;
    TEXT.bytes()
        .enumerate()
        .map(|(i, c)| {
            t += [
                0.18, 0.21, 0.16, 0.22, 0.19, 0.20, 0.23, 0.17, 0.20, 0.16, 0.20,
            ][i % 11];
            let key = keys.iter().position(|k| k.code == c).unwrap();
            let (side, digit) = match c {
                b'a' | b'q' | b'z' => (0, 4),
                b's' | b'w' | b'x' => (0, 3),
                b'd' | b'e' | b'c' => (0, 2),
                b'f' | b'r' | b't' | b'g' | b'v' | b'b' => (0, 1),
                b' ' => ((i / 8 + 1) % 2, 0),
                b'k' | b'i' | b',' => (1, 2),
                b'l' | b'o' | b'.' => (1, 3),
                b';' | b'p' | b'/' => (1, 4),
                _ => (1, 1),
            };
            Strike {
                time: t,
                key,
                side,
                digit,
            }
        })
        .collect()
}
#[derive(Clone)]
pub struct Placed {
    pub rig: Skeleton,
    pub root: V,
    pub turn: Q,
    pub side: usize,
}
impl Placed {
    /// Joints and terminal pad centers in world millimetres, thumb first.
    pub fn joint_positions(&self) -> [[V; 4]; 5] {
        self.rig.fingers.map(|f| f.joint.map(|p| self.world(p)))
    }
    fn reflect(&self, p: V) -> V {
        V::new(if self.side == 0 { p.x } else { -p.x }, p.y, -p.z)
    }
    pub fn world(&self, p: V) -> V {
        self.root + self.turn * self.reflect(p)
    }
    pub(crate) fn local(&self, p: V) -> V {
        self.reflect(self.turn.inverse() * (p - self.root))
    }
}
// Hold flexion in the anatomical plane and steer the whole chain at the MCP.
pub(crate) fn place(rig: &mut Skeleton, d: usize, goal: V, distal: f64) {
    let r = REST[d].map(V::from_array);
    let f = &mut rig.fingers[d];
    let v = goal - f.joint[0];
    let chain = |a: f64| {
        let p = Q::from_axis_angle(hinge(d, 1), a);
        let q = p * Q::from_axis_angle(hinge(d, 2), distal * a);
        (r[1] - r[0] + p * (r[2] - r[1]) + q * (r[3] - r[2]), p, q)
    };
    let (mut lo, mut hi) = (0., 1.64);
    for _ in 0..24 {
        let m = (lo + hi) * 0.5;
        if chain(m).0.length() > v.length() {
            lo = m
        } else {
            hi = m
        }
    }
    let (u, p, q) = chain(lo);
    let base = Q::from_rotation_arc(u.normalize(), v.normalize());
    f.rot = [base, base * p, base * q];
    for j in 0..3 {
        f.joint[j + 1] = f.joint[j] + f.rot[j] * (r[j + 1] - r[j]);
    }
}

pub struct Stroke {
    pub hands: [Placed; 2],
    pub keys: Vec<Key>,
    pub active: Option<Strike>,
    pub entered: usize,
}
impl Stroke {
    pub fn at(time: f64) -> Self {
        let keys = keyboard();
        let sequence = score(&keys);
        let mut active = None;
        let hands = std::array::from_fn(|side| {
            let sign = if side == 0 { -1. } else { 1. };
            let drift = V::new(
                0.52 * (time * 2.3 + sign).sin(),
                0.36 * (time * 2.2 - sign).cos(),
                0.06 * (time * 3. + sign).sin(),
            );
            let mut aim = [V::ZERO; 5];
            let mut reach = [0.; 5];
            let mut weight = [0.; 5];
            let mut press = [0.; 5];
            let mut down = [0.; 5];
            for &s in sequence.iter().filter(|s| s.side == side) {
                let t = time - s.time;
                let k = &keys[s.key];
                let d = s.digit;
                let prep = ease(-0.17, -0.048, t) * (1. - ease(0.047, 0.16, t));
                let touch = ease(-0.088, -0.032, t) * (1. - ease(0.048, 0.102, t));
                let depth = TRAVEL * ease(-0.034, -0.006, t) * (1. - ease(0.015, 0.053, t));
                if t.abs() < 0.075 {
                    active = Some(s);
                }
                // Consecutive notes by the same finger can overlap during transit.
                // Blend destinations continuously and keep an engaged pad on its key.
                let blend = prep * prep;
                weight[d] += blend;
                aim[d] += k.center * blend;
                reach[d] += prep * (1. - reach[d]);
                press[d] += touch * (1. - press[d]);
                down[d] += depth;
            }
            for (v, sum) in aim.iter_mut().zip(weight) {
                if sum > 0. {
                    *v /= sum;
                }
            }
            let mut state = State::default();
            state.angles[1..].fill([0.08, 0.72, 0.38]);
            state.active.opposition = 0.23 + 0.072 * press[0];
            state.active.spread = -0.36;
            // A small change of metacarpal arch accompanies ulnar flexion.
            state.angles[4][0] += 0.055 * press[4] + 0.022 * press[3];
            state.angles[0] = [0.13, 0.23, 0.13];

            let mut hand = Placed {
                rig: Skeleton::new(Body::default(), &state),
                side,
                root: V::new(80. * sign, -132., 53.) + drift,
                turn: Q::from_rotation_z(sign * 0.208),
            };
            let thumb = &mut hand.rig.fingers[0];
            let q = Q::from_rotation_z(0.205 - 0.028 * reach[0])
                * Q::from_rotation_x(-0.064 + 0.062 * down[0] / TRAVEL + 0.012 * drift.z);
            for j in 0..3 {
                thumb.rot[j] = q * thumb.rot[j];
                thumb.joint[j + 1] = thumb.joint[0] + q * (thumb.joint[j + 1] - thumb.joint[0]);
            }
            for d in 1..5 {
                let prep = reach[d];
                let hit = press[d];
                let neighbor = press[d - 1] + press.get(d + 1).copied().unwrap_or_default();
                let follow = |j: usize| (aim[j].y * 0.23 - 1.5 * press[j]) * reach[j];
                let sy = follow(d - 1) + if d < 4 { follow(d + 1) } else { 0. };
                let home = V::new(
                    sign * [0., 29., 49., 70., 92.][d],
                    [0., -1., 4., 0., -10.][d] + sy,
                    0.,
                ) + drift * 0.68;
                let mut target = home.lerp(aim[d] - V::Y * if d == 1 { 2. } else { 0. }, prep);
                target.z = [0., 16., 17., 16., 15.][d] + 0.45 * drift.z + 2.8 * (prep - hit)
                    - 1.6 * neighbor;
                let radius = [0., 5.62, 7.05, 7.15, 3.6][d];
                target.z = target.z * (1. - hit) + (radius - 0.26) * hit - 1.075 * down[d];
                let goal = hand.local(target);
                place(&mut hand.rig, d, goal, 0.55 + 0.08 * prep - 0.16 * hit);
            }
            hand
        });
        let entered = sequence.iter().filter(|s| time >= s.time).count();
        Self {
            keys,
            hands,
            active,
            entered,
        }
    }
    pub fn mesh(
        &self,
        side: usize,
        skin: &Surface,
        fine: &FineSkin,
        strength: f64,
    ) -> Vec<[f32; 3]> {
        self.hands[side].mesh(skin, fine, strength)
    }
}
impl Placed {
    pub(crate) fn mesh(&self, skin: &Surface, fine: &FineSkin, strength: f64) -> Vec<[f32; 3]> {
        let cage = skin.deform(&self.rig);
        let mut pts = fine.pose(&cage, strength, 1., self.rig.opposition);
        for p in &mut pts {
            *p = self
                .world(V::from_array(p.map(f64::from)))
                .as_vec3()
                .to_array();
        }
        pts
    }
}

/// Key and pulp compliance in series, with a preload and a mechanical stop.
/// Depth is measured from rendered fingertip positions in the key footprint.
pub struct Pair {
    pub pose: Stroke,
    pub meshes: [Vec<[f32; 3]>; 2],
    pub force: f64,
}
impl Pair {
    pub fn sample(time: f64, skin: &Surface, fine: &FineSkin, strength: f64) -> Self {
        let mut pose = Stroke::at(time);
        let mut meshes = std::array::from_fn(|side| pose.mesh(side, skin, fine, strength));
        let mut force = 0.;
        if let Some(hit) = pose.active {
            let k = &mut pose.keys[hit.key];
            let tip =
                pose.hands[hit.side].world(pose.hands[hit.side].rig.fingers[hit.digit].joint[3]);
            let free = meshes[hit.side]
                .iter()
                .filter(|p| {
                    (p[0] as f64 - k.center.x).abs() < k.width * 0.5
                        && (p[1] as f64 - k.center.y).abs() < 8.5
                        && (p[0] as f64 - tip.x).abs() < 11.
                        && (p[1] as f64 - tip.y).abs() < 12.
                })
                .map(|p| -(p[2] as f64))
                .fold(0., f64::max);
            let pulp = 1.36;
            k.depth = ((pulp * free - 0.28) / (pulp + 0.12)).clamp(0., TRAVEL);
            force = pulp * (free - k.depth);
            if time < hit.time && k.depth >= 1.7 {
                pose.entered += 1;
            }
        }
        // A desk rest supports the heel of each hand, with a tapered edge.
        for p in meshes
            .iter_mut()
            .flatten()
            .filter(|p| p[1] < -94. && p[2] < 15.)
        {
            let lift = ease(-94., -100., p[1] as f64) * ease(-180., -170., p[1] as f64);
            p[2] += ((REST_HEIGHT + 0.03 - p[2] as f64).max(0.) * lift) as f32;
        }
        // Include a narrow rim around each cap for triangles crossing its edge.
        for p in meshes.iter_mut().flatten().filter(|p| p[2] < 0.05) {
            for k in &pose.keys {
                if (p[0] as f64 - k.center.x).abs() < k.width * 0.5 + 1.45
                    && (p[1] as f64 - k.center.y).abs() < 9.95
                {
                    p[2] = p[2].max((0.018 - k.depth) as f32);
                }
            }
        }
        Self {
            pose,
            meshes,
            force,
        }
    }
}
