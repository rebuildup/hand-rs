use crate::{
    ease,
    pen::{Contact, Pad, Rod},
    skeleton::REST,
    Body, Skeleton, State, DT, Q, V,
};
#[derive(Clone, Copy, Debug)]
pub struct Timing {
    pub stroke: f64,
    pub close: f64,
    pub offset: f64,
    pub grip: f64,
}
impl Default for Timing {
    fn default() -> Self {
        Self {
            stroke: 0.050,
            close: 0.560,
            offset: 0.,
            grip: 0.8,
        }
    }
}
/// Thumb pad supports the mass. Index and middle pads impart an opposing couple.
/// The rod receives no target orientation or correction.
pub struct Trial {
    pub rod: Rod,
    pub center: V,
    pub tick: u64,
    pub timing: Timing,
    pub hits: [Contact; 3],
    pub pads: [Pad; 3],
    pub base: Skeleton,
    pub support: State,
}
impl Trial {
    pub fn new(timing: Timing) -> Self {
        let mut pose = State::default();
        pose.active.opposition = 0.651;
        pose.angles[3] = [0.25, 0.38, 0.16];
        pose.angles[4] = [0.38, 0.44, 0.16];
        let base = Skeleton::new(Body::default(), &pose);
        let thumb = base.fingers[0].joint[3];
        let mut rod = Rod::new(thumb);
        rod.center.z += 9. + rod.radius - rod.mass * 9.81 / 1.10;
        let mut support = State::default();
        support.advance(Body::default(), 1440, |_| Self::support_drive(0.));
        support.tick = 0;
        let mut trial = Self {
            support,
            center: rod.center,
            rod,
            tick: 0,
            timing,
            base,
            hits: [Contact::default(); 3],
            pads: [Pad {
                pos: thumb,
                speed: V::ZERO,
                radius: 9.,
            }; 3],
        };
        for i in 1..3 {
            trial.pads[i].pos = trial.target(i, 0.);
            trial.pads[i].radius = 8.;
        }
        trial
    }
    fn support_drive(t: f64) -> crate::Drive {
        let close = ease(0.15, 0.295, t) * (1. - ease(0.42, 0.675, t));
        crate::Drive {
            curl: [
                0.,
                0.6,
                0.7 - 0.16 * close,
                0.22 - 0.145 * close,
                0.32 - 0.18 * close,
            ],
            spread: -0.33 + 0.25 * close,
            ..crate::Drive::default()
        }
    }
    pub fn target(&self, i: usize, t: f64) -> V {
        let tm = self.timing;
        let sign = if i == 1 { 1. } else { -1. };
        let start = 0.20;
        let end = start + tm.stroke;
        let stroke = ease(start, end, t);
        let away = ease(end, end + 0.094, t);
        let lower = ease(end, end + 0.06, t);
        let up = ease(tm.close - 0.08, tm.close - 0.016, t);
        let catch = ease(tm.close - 0.016, tm.close + 0.014, t);
        let mut x = 15.5 - 6.5 * stroke + 8.5 * away;
        let mut y = 14. + 3. * away;
        x += (17. - x) * up;
        y += (tm.offset - y) * up;
        x -= (4. + tm.grip) * catch;
        self.center + V::new(x * sign, y * sign, -24. * (lower - up))
    }
    pub fn step(&mut self) {
        self.step_with_substeps(16)
    }
    pub fn step_with_substeps(&mut self, count: u32) {
        self.support.step(
            Body::default(),
            Self::support_drive(self.tick as f64 * DT),
            [[0.; 3]; 5],
        );
        self.tick += 1;
        for i in 1..3 {
            let pos = self.target(i, self.tick as f64 * DT);
            self.pads[i].speed = (pos - self.pads[i].pos) / DT;
            self.pads[i].pos = pos;
        }
        self.hits = self.rod.subdivide(&self.pads, count);
    }
}
impl Trial {
    /// Fit the articulated index and middle finger to the moving pad centres.
    /// Eliminate two rotational unknowns via the pole vector, solve the remaining
    /// monotone reach equation by bisection. All three bone lengths stay fixed.
    pub fn skeleton(&self) -> Skeleton {
        let mut result = self.base.clone();
        let free = Skeleton::new(Body::default(), &self.support);
        result.fingers[3..].copy_from_slice(&free.fingers[3..]);
        for d in [1, 2] {
            let f = &mut result.fingers[d];
            let rest = REST[d].map(V::from_array);
            let v = self.pads[d].pos - rest[0];
            let axis = Q::from_rotation_z(if d == 1 { -0.31 } else { -0.06 });
            let bend = |a: f64| axis * Q::from_rotation_x(a) * axis.inverse();
            let reach = |a: f64| {
                rest[1] - rest[0]
                    + bend(a) * (rest[2] - rest[1])
                    + bend(1.44 * a) * (rest[3] - rest[2])
            };
            let (mut lo, mut hi) = (0., 1.58);
            for _ in 0..40 {
                let mid = (lo + hi) * 0.5;
                if reach(mid).length() > v.length() {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let r = reach(lo);
            let align = Q::from_rotation_arc(r.normalize(), v.normalize());
            let dir = v.normalize();
            let from = (align * (rest[1] - rest[0]))
                .reject_from_normalized(dir)
                .normalize();
            let side = if d == 1 { 0.10 } else { -0.08 };
            let pole = V::new(side, 1., 0.).reject_from_normalized(dir).normalize();
            let correction =
                Q::from_axis_angle(dir, dir.dot(from.cross(pole)).atan2(from.dot(pole)));
            f.rot = [
                correction * align,
                correction * align * bend(lo),
                correction * align * bend(1.44 * lo),
            ];
            for j in 0..3 {
                f.joint[j + 1] = f.joint[j] + f.rot[j] * (rest[j + 1] - rest[j]);
            }
        }
        result
    }
    /// Correct the visible soft surface against the rod. This is a rendering
    /// correction, not an additional source of impulses on the rod.
    pub fn vertices(&self, skin: &crate::Surface) -> Vec<V> {
        let mut points = skin.deform(&self.skeleton());
        for (p, vertex) in points.iter_mut().zip(&skin.rest) {
            let axial = (*p - self.rod.center)
                .dot(self.rod.axis)
                .clamp(-self.rod.length / 2., self.rod.length / 2.);
            let center = self.rod.center + self.rod.axis * axial;
            let v = *p - center;
            if v.length() < self.rod.radius + 0.4 && vertex.nail < 0.55 {
                *p += v.normalize_or_zero() * (self.rod.radius + 0.4 - v.length());
            }
        }
        points
    }
}
