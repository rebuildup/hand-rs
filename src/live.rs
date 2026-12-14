//! Forward simulation in mm, s, N and kg. Hand commands have no pen input.
use crate::{
    pen::{Contact, Rod},
    trick::{reach, DigitLoad},
    Body, Pen, Skeleton, State, DT, Q, V,
};
#[derive(Clone, Copy)]
pub struct Material {
    pub friction: f64,
    pub backing: f64,
}
impl Default for Material {
    fn default() -> Self {
        Self {
            friction: 0.52,
            backing: 1.,
        }
    }
}
#[derive(Default, Clone, Copy, Debug)]
pub struct Patch {
    pub hit: Contact,
    pub normal: V,
    pub shear: V,
    pub torque: V,
    pub nail_force: f64,
    pub peak_kpa: f64,
    pub slip_fraction: f64,
    pub slip_speed: f64,
}
#[derive(Default, Clone, Copy)]
pub struct PadState {
    pub offset: V,
    pub velocity: V,
    strain: [V; 5],
}
#[derive(Clone, Copy)]
pub struct Hand {
    pub position: [V; 3],
    pub nail: [V; 3],
}
pub fn rig_at(pads: [V; 3], time: f64) -> Skeleton {
    let mut pose = State::default();
    let release = crate::ease(-0.10, 0.02, time) * (1. - crate::ease(0.26, 0.41, time));
    pose.active.wrist =
        -0.212 * crate::ease(0.01, 0.13, time) * (1. - crate::ease(0.13, 0.27, time));
    pose.active.opposition =
        0.77 + 0.09 * crate::ease(0., 0.13, time) * (1. - crate::ease(0.26, 0.43, time));
    pose.active.spread = -0.55;
    pose.active.roll =
        -0.59 / 1.32 * crate::ease(0.54, 0.86, time) * (1. - crate::ease(1.27, 1.72, time));
    pose.angles[2] = [0.67, 0.63, 0.29];
    let walk = crate::ease(0.56, 0.78, time) * (1. - crate::ease(1.29, 1.65, time));
    pose.angles[3] = [
        0.74 - 0.52 * release - 0.61 * walk,
        1.48 - 0.12 * release,
        0.96,
    ];
    pose.angles[4] = [
        0.21 - 0.20 * release - 0.14 * walk,
        1.50 - 0.13 * release,
        0.95,
    ];
    let close = crate::ease(1.43, 1.71, time);
    // The ulnar digits flex together as the hand comes out of the roll.
    for (d, angles) in [(3, [1.24, 1.46, 0.91]), (4, [1.47, 1.50, 1.14])] {
        for (theta, goal) in pose.angles[d].iter_mut().zip(angles) {
            *theta += close * (goal - *theta);
        }
    }
    let mut s = Skeleton::new(Body::default(), &pose);
    s.grasp = close;
    for (d, angle) in [(3, 0.042), (4, -0.05)] {
        let rot = s.wrist * Q::from_rotation_y(angle * close) * s.wrist.inverse();
        let f = &mut s.fingers[d];
        for j in 0..3 {
            f.rot[j] = rot * f.rot[j];
            f.joint[j + 1] = f.joint[0] + rot * (f.joint[j + 1] - f.joint[0]);
        }
    }
    for (d, p) in pads.into_iter().enumerate() {
        reach(&mut s, d, p)
    }
    s
}
impl Hand {
    pub fn new(position: [V; 3], time: f64) -> Self {
        let s = rig_at(position, time);
        let nail = std::array::from_fn(|d| {
            s.fingers[d].rot[2]
                * [
                    V::new(0.83, -0.55, -0.13),
                    V::new(-0.02, 0.4, -0.92),
                    V::new(-0.04, 0.4, -0.92),
                ][d]
                    .normalize()
        });
        Self { position, nail }
    }
}
#[derive(Clone, Copy)]
pub struct World {
    pub rod: Rod,
    pub digits: [PadState; 3],
    pub patches: [Patch; 3],
    pub supports: [Contact; 5],
    pub material: Material,
    pub balance: f64,
    pub angle: f64,
}
impl World {
    pub fn start(pen: Pen, material: Material) -> Self {
        assert!((5.0..=32.).contains(&pen.mass_g) && (-18.0..=18.).contains(&pen.balance_mm));
        assert!(
            (0.0..=1.2).contains(&material.friction) && (0.0..=1.5).contains(&material.backing)
        );
        let mut rod = Rod::new(V::new(11.8 + pen.balance_mm, 108.63, 66.14));
        rod.mass = pen.mass_g * 0.001;
        rod.axis = V::X;
        Self {
            rod,
            material,
            balance: pen.balance_mm,
            digits: Default::default(),
            patches: Default::default(),
            supports: Default::default(),
            angle: 0.,
        }
    }
    pub fn barrel(&self) -> V {
        self.rod.center - self.rod.axis * self.balance
    }
    pub fn positions(&self, h: Hand) -> [V; 3] {
        std::array::from_fn(|i| h.position[i] + self.digits[i].offset)
    }
    /// Reactions on the three compliant tips. For the remaining contacts
    /// the hand receives `-supports[d].force` at `supports[d].point`.
    pub fn reactions(&self, rig: &Skeleton) -> [DigitLoad; 3] {
        std::array::from_fn(|i| {
            let p = self.patches[i];
            let force = -p.hit.force;
            DigitLoad {
                point: p.hit.point,
                force,
                moments: std::array::from_fn(|j| {
                    (p.hit.point - rig.fingers[i].joint[j]).cross(force) - p.torque
                }),
            }
        })
    }
    /// Advance the soft pads alone for one DT. For full hand collisions
    /// use Performance::simulate or step_hand with adjoining 100 Hz envelopes.
    pub fn advance(&mut self, hand: Hand, velocity: [V; 3]) {
        self.advance_with_support(hand, velocity, Default::default())
    }
    pub fn step_hand(&mut self, h: Hand, velocity: [V; 3], a: Support, b: Support, t: f64) {
        let hits = self.secondary(a, b, t);
        self.advance_with_support(h, velocity, hits);
    }
    pub fn support_load(&self) -> f64 {
        self.supports.iter().map(|h| h.force.length()).sum()
    }
    fn advance_with_support(&mut self, hand: Hand, velocity: [V; 3], supports: [Contact; 5]) {
        self.supports = supports;
        let r = self.rod;
        let mut total = -9.81 * r.mass * V::Z;
        let mut moment = V::ZERO;
        for i in 0..3 {
            let state = &mut self.digits[i];
            let pos = hand.position[i] + state.offset;
            let speed = velocity[i] + state.velocity;
            let axial =
                ((pos - r.center).dot(r.axis) + self.balance).clamp(-70., 73.) - self.balance;
            let gap = r.center + r.axis * axial - pos;
            let distance = gap.length();
            let pad = if i == 0 { 9.5 } else { 8.4 };
            let depth = pad + r.radius - distance;
            let mut p = Patch::default();
            if depth > 0. && distance > 1e-8 {
                let n = gap / distance;
                let lever = r.axis * axial - n * r.radius;
                let relative = r.velocity + r.omega.cross(lever) - speed;
                let vn = relative.dot(n);
                let dorsal = n.dot(hand.nail[i]);
                let plate = crate::ease(0.53, 0.96, dorsal);
                let back = self.material.backing * (0.15 + 0.26 * dorsal.abs() + 1.7 * plate);
                let elastic = 1.38 * depth * depth.sqrt();
                let load = (elastic * (1. + back) - 0.0048 * depth.sqrt() * vn).max(0.);
                if load > 0. {
                    let a = (pad * depth).sqrt();
                    let b = a * (r.radius / (r.radius + pad)).sqrt();
                    let area = std::f64::consts::PI * a * b;
                    let u = r.axis.reject_from_normalized(n).normalize_or_zero();
                    let v = n.cross(u);
                    let mu = self.material.friction * (1. - 0.45 * plate * self.material.backing);
                    let mut shear = V::ZERO;
                    let mut torque = V::ZERO;
                    let mut slip = 0.;
                    for (j, off) in [
                        V::ZERO,
                        u * a * 0.68,
                        -u * a * 0.68,
                        v * b * 0.68,
                        -v * b * 0.68,
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let weight = if j == 0 { 0.36 } else { 0.16 };
                        let dv = (relative + r.omega.cross(off)).reject_from_normalized(n);
                        let k = 0.19 * depth.sqrt() * if j == 0 { 1. } else { 1.25 };
                        let trial = state.strain[j].reject_from_normalized(n) + dv * DT;
                        let traction = k * trial + 0.0011 * dv;
                        let max = mu * load;
                        let f = traction.clamp_length_max(max);
                        if traction.length_squared() > max * max {
                            slip += weight;
                        }
                        state.strain[j] = trial.clamp_length_max(max / k);
                        shear -= weight * f;
                        torque -= weight * off.cross(f);
                    }
                    let force = n * load + shear;
                    total += force;
                    moment += lever.cross(force) + torque;
                    let pressure = 1e6 * load / area;
                    p = Patch {
                        hit: Contact {
                            force,
                            point: r.center + lever,
                            compression: depth,
                            area,
                            pressure,
                        },
                        normal: n,
                        shear,
                        torque,
                        nail_force: load.min(back * elastic),
                        peak_kpa: 0.0015 * pressure,
                        slip_fraction: slip,
                        slip_speed: relative.reject_from_normalized(n).length(),
                    };
                }
            }
            if p.hit.compression == 0. {
                state.strain = [V::ZERO; 5]
            }
            self.patches[i] = p;
            let reaction = -p.hit.force;
            let restoring = -1.85 * state.offset - 0.008 * state.velocity;
            state.velocity += (reaction + restoring) * (1000. * DT / 0.014);
            state.offset += state.velocity * DT;
        }
        for h in self.supports {
            total += h.force;
            moment += (h.point - r.center).cross(h.force);
        }
        let it = r.mass * (1876. - self.balance * self.balance);
        let iz = r.mass * r.radius * r.radius * 0.5;
        let l = it * r.omega + (iz - it) * r.axis * r.omega.dot(r.axis) + moment * (1000. * DT);
        let axis = (Q::from_scaled_axis(l * (DT / it)) * r.axis).normalize();
        self.angle += r
            .axis
            .cross(axis)
            .z
            .atan2(r.axis.x * axis.x + r.axis.y * axis.y);
        self.rod.axis = axis;
        self.rod.omega = l / it + axis * (l.dot(axis) * (1. / iz - 1. / it));
        self.rod.velocity += total * (DT * 1000. / r.mass);
        self.rod.center += self.rod.velocity * DT;
    }
}

impl Patch {
    pub fn load(&self) -> f64 {
        self.normal.dot(self.hit.force)
    }
}

/// A read-only output of the forward solver. Time zero is the start of the clip.
pub struct Frame {
    pub time: f64,
    pub state: World,
    pub pads: [V; 3],
}
impl Frame {
    pub fn hits(&self) -> [Contact; 3] {
        self.state.patches.map(|p| p.hit)
    }
    pub fn skeleton(&self) -> Skeleton {
        rig_at(self.pads, self.time - 0.12)
    }
    pub fn vertices(&self, skin: &crate::Surface, rig: &Skeleton) -> Vec<V> {
        crate::trick::ContactPose {
            rod: self.state.rod,
            barrel: self.state.barrel(),
            pads: self.pads,
            hits: self.hits(),
        }
        .vertices(skin, rig)
    }
}
/// Baked simulation, indexed by physics tick. No pen states in the input clip.
pub struct Performance(pub Vec<Frame>);
impl Performance {
    /// 100 Hz motor commands, Catmull–Rom interpolated at 2400 Hz.
    /// Delay applies only to the index returning for the catch, in 10 ms units.
    pub fn new(pen: Pen, material: Material, delay: usize) -> Self {
        assert!((0.0..=2.0).contains(&pen.middle_gain) && delay <= 10);
        let keys: Vec<_> = include_str!("../assets/fingertips.csv")
            .lines()
            .map(|line| {
                let mut it = line.split(',').map(|x| x.parse::<f64>().unwrap());
                std::array::from_fn(|_| {
                    V::new(it.next().unwrap(), it.next().unwrap(), it.next().unwrap())
                })
            })
            .collect();
        let frames: Vec<_> = keys
            .iter()
            .enumerate()
            .map(|(i, &line)| {
                let mut position: [V; 3] = line;
                let time = i as f64 / 100. - 0.12;
                if pen.middle_gain != 1. {
                    let gain = (pen.middle_gain - 1.)
                        * crate::ease(-0.06, 0., time)
                        * (1. - crate::ease(0.072, 0.11, time));
                    position[2] += gain * (line[2] - keys[0][2]);
                }
                if i > 36 && delay > 0 {
                    let blend = 1. - crate::ease(0.45, 0.52, time);
                    position[1] = line[1].lerp(keys[i.saturating_sub(delay).max(36)][1], blend);
                }
                // Add closing travel to the pads, leaving the pen entirely free.
                let squeeze = crate::ease(1.45, 1.70, time);
                position[0] += V::Y * (0.36 * squeeze);
                position[1] -= V::Y * (0.28 * squeeze);
                position[2] -= V::Y * (0.28 * squeeze);
                Hand::new(position, time)
            })
            .collect();
        Self::simulate(World::start(pen, material), &frames)
    }
    pub fn simulate(mut s: World, frames: &[Hand]) -> Self {
        assert!(!frames.is_empty());
        let mut result = Vec::with_capacity(frames.len() * 24);
        let envelopes: Vec<_> = frames
            .iter()
            .enumerate()
            .map(|(i, h)| Support::from_rig(&rig_at(h.position, i as f64 / 100. - 0.12)))
            .collect();
        let mut old = frames[0];
        // Preload the grip for one sample before exposure.
        for i in 0..frames.len() {
            let a = frames[i.saturating_sub(2)];
            let b = frames[i.saturating_sub(1)];
            let c = frames[i];
            let d = frames[(i + 1).min(frames.len() - 1)];
            for k in 1..=24 {
                let t = k as f64 / 24.;
                let h = Hand {
                    position: std::array::from_fn(|j| {
                        let m = (c.position[j] - a.position[j]) * 0.5;
                        let n = (d.position[j] - b.position[j]) * 0.5;
                        b.position[j].lerp(c.position[j], t * t * (3. - 2. * t))
                            + t * (1. - t) * ((1. - t) * m - t * n)
                    }),
                    nail: std::array::from_fn(|j| b.nail[j].lerp(c.nail[j], t).normalize()),
                };
                let v = std::array::from_fn(|j| (h.position[j] - old.position[j]) / DT);
                s.step_hand(h, v, envelopes[i.saturating_sub(1)], envelopes[i], t);
                old = h;
                if i > 0 || k == 24 {
                    result.push(Frame {
                        time: result.len() as f64 * DT,
                        state: s,
                        pads: s.positions(h),
                    });
                }
            }
        }
        Self(result)
    }
    pub fn get(&self, tick: u32) -> &Frame {
        &self.0[(tick as usize).min(self.0.len() - 1)]
    }
}

/// Kinematically driven inner envelopes of the phalanges and metacarpals.
/// These catch missed throws. The three soft terminal pads remain separate.
#[derive(Clone, Copy)]
pub struct Support(pub [[V; 6]; 5]);
impl Support {
    pub fn from_rig(rig: &Skeleton) -> Self {
        Self(std::array::from_fn(|d| {
            let q = rig.fingers[d].joint;
            let wrist = rig.wrist
                * V::new(
                    [18., 21., 8., -9., -24.][d],
                    18.,
                    [17., 11., 8., 10., 14.][d],
                )
                + rig.shift;
            let forearm = V::new([17., 18., 7., -9., -20.][d], -44., 3.);
            [
                forearm,
                wrist,
                q[0] + rig.wrist * V::Z * [0., 8., 4., 5., 6.][d],
                q[1],
                q[2],
                q[3],
            ]
        }))
    }
}
impl World {
    fn secondary(&self, a: Support, b: Support, t: f64) -> [Contact; 5] {
        let r = self.rod;
        let center = self.barrel();
        std::array::from_fn(|d| {
            let mut deepest = 0.;
            let mut hit = Contact::default();
            // Each segment has a rounded core. Linear radii narrow towards the nail.
            let radii = match d {
                0 => [15., 18., 15., 10., 6.3, 6.3],
                1 | 2 => [17., 18., 14., 8.5, 7.6, 5.0],
                3 => [16., 17., 13., 8., 7., 6.25],
                _ => [15., 18., 12., 7., 6.5, 5.9],
            };
            for j in 0..5 {
                let a0 = a.0[d][j];
                let a1 = a.0[d][j + 1];
                let b0 = b.0[d][j];
                let b1 = b.0[d][j + 1];
                let start = a0.lerp(b0, t);
                let end = a1.lerp(b1, t);
                let edge = end - start;
                let span = edge.length_squared();
                if span < 1e-10 {
                    continue;
                }
                // Closest pair of points on a finite bone and the rod.
                let w = start - center;
                let s = edge.dot(r.axis);
                let closest =
                    ((w.dot(r.axis) * s - w.dot(edge)) / (span - s * s).max(1e-10)).clamp(0., 1.);
                let axial = (w + edge * closest).dot(r.axis).clamp(-70., 73.);
                let u = ((s * axial - w.dot(edge)) / span).clamp(0., 1.);
                let p = start + u * edge;
                let axial = (p - center).dot(r.axis).clamp(-70., 73.);
                let gap = center + axial * r.axis - p;
                let distance = gap.length();
                let radius = radii[j] * (1. - u) + radii[j + 1] * u;
                let depth = radius + r.radius - distance;
                if depth <= deepest || distance < 1e-8 {
                    continue;
                }
                let normal = gap / distance;
                let point = center + axial * r.axis - r.radius * normal;
                let v = r.velocity + r.omega.cross(point - r.center)
                    - 100. * (b0 - a0).lerp(b1 - a1, u);
                let vn = v.dot(normal);
                let load = (depth.sqrt() * (2.6 * depth - 0.008 * vn)).max(0.);
                // A yielding support, to limit impact loads against the kinematic hand.
                let load = 5. * (load / 5.).tanh();
                if load <= 0. {
                    continue;
                }
                let slip = v - vn * normal;
                let force = normal * load
                    - self.material.friction * load * slip / (16. + slip.length_squared()).sqrt();
                let area =
                    std::f64::consts::PI * radius * depth * (r.radius / (radius + r.radius)).sqrt();
                hit = Contact {
                    point,
                    force,
                    compression: depth,
                    area,
                    pressure: load * 1e6 / area,
                };
                deepest = depth;
            }
            hit
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separation_erases_stick_history() {
        let mut s = World::start(Pen::default(), Material::default());
        let mut h = Hand {
            position: [V::ZERO; 3],
            nail: [V::Y; 3],
        };
        h.position[0] = s.rod.center - 14. * V::Z;
        s.advance(h, [V::X; 3]);
        assert!(s.digits[0].strain[0].length() > 0.);
        h.position[0] = V::ZERO;
        s.advance(h, [V::ZERO; 3]);
        assert_eq!(s.digits[0].strain, [V::ZERO; 5]);
    }
}
