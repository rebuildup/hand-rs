//! Absolute-time motion studies. World units: mm, +Z up, right hand.
use crate::{
    ease,
    folds::FineSkin,
    typing::{place, Placed},
    Body, Skeleton, State, Surface, Q, V,
};
use std::f64::consts::{PI, TAU};
mod props;
mod writing;
pub type Point = [f32; 3];
pub const TITLES: [&str; 6] = ["writing", "phone", "piano", "pads", "mixer", "wave"];
pub const DURATION: f64 = 4.0;
pub struct Scene {
    /// Focus xyz, horizontal span, azimuth, elevation from overhead.
    pub camera: [f32; 6],
    pub hand: Vec<Point>,
    /// Unindexed triangles with a packed RGB24 swatch per vertex.
    pub triangles: Vec<[f32; 4]>,
    pub contact: [f64; 5],
    pub tips: [V; 5],
}
const INK: u32 = 0x22272f;
const WHITE: u32 = 0xe5e2dc;
const AMBER: u32 = 0xf57c49;
const BLUE: u32 = 0x69c6c4;
fn pulse(t: f64, start: f64, end: f64, r: f64) -> f64 {
    ease(start - r, start, t) * (1. - ease(end, end + r, t))
}
impl Scene {
    pub fn sample(id: usize, t: f64, skin: &Surface, fine: &FineSkin, w: f64) -> Self {
        Self::with_joints(id, t, skin, fine, w).0
    }
    pub(crate) fn with_joints(
        id: usize,
        t: f64,
        skin: &Surface,
        fine: &FineSkin,
        w: f64,
    ) -> (Self, [[V; 4]; 5]) {
        let mut scene = Scene {
            camera: [0., -38., 26., 255., -0.18, 0.55],
            hand: Vec::new(),
            triangles: Vec::new(),
            contact: [0.; 5],
            tips: [V::ZERO; 5],
        };
        let joints = match id {
            0 => scene.write(t, skin, fine, w),
            1..=4 => {
                let mut m = Playing::default();
                match id {
                    1 => scene.phone(t, &mut m),
                    2 => scene.piano(t, &mut m),
                    3 => scene.pads(t, &mut m),
                    _ => scene.mix(t, &mut m),
                }
                scene.solve(m, skin, fine, w)
            }
            5 => scene.wave(t, skin, fine, w),
            _ => panic!("unknown study"),
        };
        (scene, joints)
    }
    pub fn encode(&self, out: &mut Vec<f32>) {
        out.clear();
        out.extend(self.camera);
        out.extend(self.contact.map(|x| x as f32));
        out.push(self.triangles.len() as f32);
        out.extend(self.hand.iter().flatten().copied());
        out.extend(self.triangles.iter().flatten().copied());
    }
}
struct Playing {
    root: V,
    targets: [V; 5],
    touch: [f64; 5],
    lift: [f64; 5],
    resting_level: f64,
    half_width: f64,
}
impl Default for Playing {
    fn default() -> Self {
        let targets = std::array::from_fn(|i| {
            V::new(
                [-60., -33., -10., 13., 36.][i],
                [-40., 0., 4., 0., -10.][i],
                0.,
            )
        });
        Self {
            root: V::new(0., -129., 56.),
            targets,
            touch: [0.; 5],
            lift: [0.; 5],
            resting_level: 0.,
            half_width: 1000.,
        }
    }
}
impl Scene {
    fn solve(&mut self, m: Playing, skin: &Surface, fine: &FineSkin, w: f64) -> [[V; 4]; 5] {
        let mut state = State::default();
        state.active.opposition = 0.24 + 0.04 * m.touch[1];
        state.active.spread = -0.26;
        state.angles[0] = [0.13, 0.23, 0.13];
        state.angles[1..].fill([0.11, 0.72, 0.38]);
        for i in 1..5 {
            state.angles[i][0] += 0.11 * m.touch[i];
        }
        let mut h = Placed {
            rig: Skeleton::new(Body::default(), &state),
            side: 1,
            root: m.root,
            turn: Q::IDENTITY,
        };
        // Give the flexed PIP/DIP enough soft tissue to distribute curvature.
        h.rig.grasp = 0.76;
        // Keep the free thumb clear when loading another digit lowers the palm.
        let q = Q::from_rotation_x(-0.095 - 0.018 * m.touch[1]);
        let thumb = &mut h.rig.fingers[0];
        for j in 0..3 {
            thumb.rot[j] = q * thumb.rot[j];
            thumb.joint[j + 1] = thumb.joint[0] + q * (thumb.joint[j + 1] - thumb.joint[0]);
        }
        let mut goals = m.targets;
        for (i, p) in goals.iter_mut().enumerate().skip(1) {
            let neighbor = m.touch[i - 1] + m.touch.get(i + 1).copied().unwrap_or_default();
            let clearance = [0., 10., 11., 9., 8.][i] + m.lift[i] - 1.9 * neighbor;
            p.z += [0., 5.4, 7.0, 7.1, 4.3][i] + clearance * (1. - m.touch[i]) - 0.45 * m.touch[i];
        }
        // Use the skin patch measured after subdivision to correct distal height.
        // Iterate in joint space. Bone lengths stay fixed for every pass.
        for pass in 0..2 {
            for (i, &goal) in goals.iter().enumerate().skip(1) {
                let local = h.local(goal);
                place(
                    &mut h.rig,
                    i,
                    local,
                    0.60 - 0.17 * m.touch[i] + 0.06 * (m.lift[i] * 0.2).tanh(),
                );
            }
            self.hand = h.mesh(skin, fine, w);
            self.tips = h.rig.fingers.map(|f| h.world(f.joint[3]));
            if pass == 1 || m.touch.iter().all(|&a| a == 0.) {
                break;
            }
            for (i, p) in goals.iter_mut().enumerate().skip(1) {
                if m.touch[i] <= 0. {
                    continue;
                }
                let z = self.low(i);
                let correction = (m.targets[i].z - 0.42 - z).clamp(-2., 3.);
                p.z += m.touch[i] * correction;
            }
        }
        self.contact = m.touch;
        // Support fingers on moving key tops and the shared instrument surface.
        for p in self.hand.iter_mut().filter(|p| p[2] < 0.05) {
            let floor = m.targets[1..]
                .iter()
                .find(|k| (p[0] as f64 - k.x).abs() <= m.half_width)
                .map_or(m.resting_level, |k| k.z);
            p[2] = p[2].max(floor as f32 + 0.045);
        }
        h.joint_positions()
    }
    pub fn low(&self, i: usize) -> f64 {
        self.hand
            .iter()
            .map(|p| V::from_array(p.map(f64::from)))
            .filter(|p| {
                let r = *p - self.tips[i];
                r.x * r.x + r.y * r.y < 110.
            })
            .map(|p| p.z)
            .fold(f64::INFINITY, f64::min)
    }
    fn phone(&mut self, t: f64, m: &mut Playing) {
        self.camera = [-23., -24., 16., 275., -0.25, 0.43];
        let pinch = pulse(t, 0.48, 1.72, 0.25);
        let zoom = ease(0.57, 1.55, t);
        let drag = pulse(t, 2.28, 3.39, 0.26);
        let scroll = ease(2.32, 3.36, t);
        let x = -22.;
        let y = -6.;
        m.touch[1] = pinch + drag;
        m.touch[2] = pinch;
        m.root += V::new(
            4. * drag,
            -9. * drag + 18. * scroll,
            2. * (1. - pinch - drag),
        );
        let a = zoom * (1. - ease(1.75, 2.2, t));
        let v = (scroll - 0.5) * 36. * drag;
        m.targets[1] = V::new(x - 11. - 13. * a + 7. * drag, 2. + v - 5. * a, 0.);
        m.targets[2] = V::new(x + 11. + 13. * a, 5. + a * 5. + 0.48 * v, 0.);
        m.targets[3].x += 8. * a;
        m.targets[4].x += 5. * a;
        m.lift[2] = 7. * drag;
        m.lift[3] = 3. + 3. * pinch;
        self.block([x, y, -5.], [79., 155., 9.], 8., 0x8b9099);
        self.block([x, y, -0.55], [77., 153., 0.84], 8., 0x10151b);
        self.block([x, y, -0.15], [72., 148., 0.20], 7., 0x1b323c);
        // A small navigable street map, clipped to the display.
        let scale = 1. + zoom * 0.85;
        for i in -6..7 {
            let x0 = i as f64 * 12. * scale;
            let y0 = i as f64 * 16. * scale + scroll * 39.;
            if x0.abs() < 34. {
                self.block(
                    [x + x0, y, -0.047],
                    [1.3 * scale, 139., 0.016],
                    0.,
                    0x41606a,
                );
            }
            if y0.abs() < 68. {
                self.block([x, y + y0, -0.037], [69., 1.8 * scale, 0.016], 0., 0x41606a);
            }
        }
        self.block(
            [x + 5. * scale, y - 10. * scale + scroll * 39., -0.028],
            [7. * scale, 10. * scale, 0.016],
            1.,
            0x4d967e,
        );
        self.disc(x - 5., y - 8. + scroll * 39., -0.01, 4.8, AMBER);
        self.disc(x - 5., y - 8. + scroll * 39., 0., 2., WHITE);
        self.block([x, y + 67., -0.022], [22., 5., 0.032], 2., 0x090f14);
        self.block([x, y - 69., -0.022], [23., 1.1, 0.032], 0.4, WHITE);
    }
    fn piano(&mut self, t: f64, m: &mut Playing) {
        self.camera = [0., -15., 20., 333., 0.10, 0.55];
        let mut press = [0.; 4];
        for (i, d) in [0, 1, 2, 3, 2, 1, 0, 2, 1, 3, 2, 1].iter().enumerate() {
            let at = 0.28 + i as f64 * 0.215;
            press[*d] += pulse(t, at, at + 0.098, 0.084);
            m.lift[d + 1] += 5. * pulse(t, at - 0.123, at - 0.089, 0.085);
        }
        for i in [0, 2, 3] {
            press[i] += pulse(t, 3.08 + i as f64 * 0.015, 3.61, 0.12);
        }
        self.block([0., 10., -18.], [370., 164., 12.], 3., INK);
        self.block([0., 87., 2.], [370., 28., 21.], 2., 0x292629);
        self.block([0., 73., 2.], [370., 2., 6.], 0., 0x903226);
        m.root += V::new(3. * (4. * t).sin(), 5. + 3. * (3. * t).cos(), -3.);
        m.half_width = 9.5;

        for i in -7..=8 {
            let x = (i as f64 - 0.5) * 23.;
            let down = if (-1..=2).contains(&i) {
                let j = (i + 1) as usize;
                m.touch[j + 1] = press[j];
                m.targets[j + 1].x = x;
                m.targets[j + 1].z = -6.2 * press[j];
                6.2 * press[j]
            } else {
                0.
            };
            self.block(
                [x, 1., -5. - down],
                [22.15, 145., 10.],
                0.8,
                if down > 3. { 0xffe2b0 } else { 0xe7e4d9 },
            );
            if ![2, 6].contains(&(i + 2i32).rem_euclid(7)) {
                self.block([x + 11.5, 55., 4.], [13., 47., 16.], 1.2, 0x202127);
            }
        }
    }
    fn pads(&mut self, t: f64, m: &mut Playing) {
        self.camera = [0., -17., 21., 253., 0.47, 0.69];
        self.block([0., 0., -8.], [146., 133., 12.], 6., INK);
        let mut light = [0.; 16];
        let mut pos = [0.; 4];
        for (i, d) in [
            0, 2, 0, 1, 3, 1, 0, 2, 1, 2, 3, 0, 0, 1, 2, 3, 0, 2, 0, 1, 3, 2, 1, 0,
        ]
        .iter()
        .enumerate()
        {
            let at = 0.32 + i as f64 * 0.145;
            let j = *d + 1;
            let row = if (i / 4 + i % 3) % 2 == 0 { 1 } else { 2 };
            let approach = pulse(t, at - 0.045, at + 0.041, 0.115);
            let hit = pulse(t, at, at + 0.023, 0.061);
            m.touch[j] += hit;
            m.lift[j] += 7. * pulse(t, at - 0.093, at - 0.067, 0.053);
            pos[*d] += (row as f64 * 26. - 39.) * approach;
            light[4 * row + *d] += pulse(t, at, at + 0.052, 0.077);
        }
        m.root.y += 5.;
        m.root.z -= 4.;
        for (i, l) in light.into_iter().enumerate() {
            let x = (i % 4) as f64 * 26. - 39.;
            let y = (i / 4) as f64 * 26. - 39.;
            if i < 4 {
                m.targets[i + 1] = V::new(x, pos[i], 0.);
            }
            let color = if l > 0.2 {
                0xffaf60
            } else {
                [0xb86253, 0x577e83, 0x647587, 0x414b5b][i / 4]
            };
            self.block([x, y, -1.5], [24., 24., 3.], 2., color);
            self.block(
                [x, y + 8., -0.02],
                [14., 1., 0.05],
                0.,
                if l > 0.2 { WHITE } else { 0x9ca5aa },
            );
        }
        for i in 0..8 {
            self.disc(
                -60.,
                -41. + 12. * i as f64,
                -1.9,
                2.5,
                if (t * 7.) as i32 % 8 == i {
                    AMBER
                } else {
                    0x677180
                },
            );
        }
    }
    fn mix(&mut self, t: f64, m: &mut Playing) {
        self.camera = [0., -15., 20., 271., -0.37, 0.48];
        self.block([0., 0., -15.], [225., 166., 12.], 4., 0x363f49);
        let a = ease(0.55, 1.65, t);
        let b = ease(2.0, 3.36, t);
        let dy = [
            -14. + 29. * a - 18. * b,
            7. - 18. * a + 19. * b,
            -9. + 19. * b,
            -13.,
        ];
        m.resting_level = -9.;
        m.half_width = 10.;
        m.root.y += 4.;
        for i in -2..6 {
            let x = (i as f64 - 1.5) * 24.;
            let y = if (0..4).contains(&i) {
                let j = i as usize;
                m.touch[j + 1] = match j {
                    0 | 1 => pulse(t, 0.44, 3.5, 0.31),
                    2 => pulse(t, 1.93, 3.5, 0.32),
                    _ => 0.,
                };
                m.targets[j + 1] = V::new(x, dy[j], 0.);
                dy[j]
            } else {
                (i as f64 * 7.).sin() * 23.
            };
            self.block([x, 0., -8.9], [2., 88., 0.3], 0., 0x161c24);
            for j in -5..6 {
                self.block(
                    [x + 8., j as f64 * 8., -8.9],
                    [if j % 5 == 0 { 6. } else { 3. }, 0.6, 0.3],
                    0.,
                    0xabb2b3,
                );
            }
            self.block(
                [x, y, -4.55],
                [15., 20., 9.],
                1.,
                if i == 0 { AMBER } else { 0xcac7ba },
            );
            self.block([x, y, -0.04], [15., 1.6, 0.08], 0., INK);
            self.disc(x, 61., -4., 7., 0x1e262b);
            self.block([x + 1., 65., -3.85], [1.3, 4.5, 0.35], 0., BLUE);
            for j in 0..5 {
                self.block(
                    [x - 7. + j as f64 * 3.5, -57., -8.8],
                    [2., 4., 0.5],
                    0.,
                    if y > 12. * (j as f64 - 2.) { BLUE } else { INK },
                );
            }
        }
    }
    fn wave(&mut self, t: f64, skin: &Surface, fine: &FineSkin, w: f64) -> [[V; 4]; 5] {
        self.camera = [0., 96., 21., 331., -0.13, 0.33];
        let mut s = State::default();
        s.active.spread = 0.35;
        s.active.opposition = 0.06 + 0.04 * pulse(t, 1.51, 2.16, 0.48);
        s.active.roll = 0.22 * (t * 1.55).sin();
        s.angles[0] = [0.01, 0.14, 0.21];
        for (i, angles) in s.angles.iter_mut().enumerate().skip(1) {
            let start = 0.19 + 0.293 * (4 - i) as f64;
            let end = 2.1 + 0.346 * (i - 1) as f64;
            let flex = |lag| pulse(t, start + lag + 0.35, end + lag, 0.36);
            *angles = [
                0.06 + 0.83 * flex(0.11),
                0.07 + 1.28 * flex(0.),
                0.04 + 0.81 * flex(-0.045),
            ];
        }
        let mut rig = Skeleton::new(Body::default(), &s);
        rig.grasp = 0.66 * pulse(t, 0.75, 3., 0.59);
        self.hand = fine.pose(&skin.deform(&rig), w, 1., rig.opposition);
        self.tips = rig.fingers.map(|f| f.joint[3]);
        rig.fingers.map(|f| f.joint)
    }
}
