//! Force-controlled ThumbAround. The reference hand supplies a finite set of
//! compressive contacts. A different pen that misses a contact leaves the plan.
use crate::{
    anatomy::hinge,
    ease,
    pen::{Contact, Rod},
    skeleton::REST,
    throw::*,
    Body, Skeleton, State, Surface, Q, V,
};
#[derive(Clone, Copy, Default)]
pub struct Sample {
    pub pose: Phase,
    pub touch: [Touch; 3],
}
pub struct Trial {
    pub tick: u64,
    pub rod: Rod,
    pub hits: [Contact; 3],
    pub pen: Pen,
    pub path: Vec<Sample>,
    reference: Vec<Sample>,
    drop_at: Option<usize>,
    pub pads: [V; 3],
    pub released: bool,
}
pub(crate) fn reach(rig: &mut Skeleton, d: usize, goal: V) {
    let f = &mut rig.fingers[d];
    let rest = REST[d].map(V::from_array);
    let v = goal - f.joint[0];
    let dir = v.normalize();
    let wrist = rig.wrist;
    let chain = |a: f64| {
        let p = Q::from_axis_angle(hinge(d, 1), a);
        let q = p * Q::from_axis_angle(hinge(d, 2), a * if d == 0 { 0.41 } else { 0.52 });
        (
            rest[1] - rest[0] + p * (rest[2] - rest[1]) + q * (rest[3] - rest[2]),
            p,
            q,
        )
    };
    let mut lo = 0.;
    let mut hi = 1.67;
    for _ in 0..36 {
        let t = (lo + hi) * 0.5;
        if chain(t).0.length() > v.length() {
            lo = t
        } else {
            hi = t
        }
    }
    let (r, p, q) = chain(lo);
    let aim = Q::from_rotation_arc(r.normalize(), dir);
    let from = (aim * (rest[1] - rest[0]))
        .reject_from_normalized(dir)
        .normalize();
    let pole = (wrist
        * match d {
            0 => V::new(1., -0.29, 0.46),
            1 => V::new(0.42, 1., -0.11),
            _ => V::new(-0.04, 1., -0.23),
        })
    .reject_from_normalized(dir)
    .normalize();
    let base = Q::from_axis_angle(dir, dir.dot(from.cross(pole)).atan2(from.dot(pole))) * aim;
    f.rot = [base, base * p, base * q];
    for j in 0..3 {
        f.joint[j + 1] = f.joint[j] + f.rot[j] * (rest[j + 1] - rest[j]);
    }
}
impl Trial {
    pub fn new(pen: Pen) -> Self {
        assert!((5.0..=32.0).contains(&pen.mass_g));
        assert!((-18.0..=18.0).contains(&pen.balance_mm));
        assert!((0.0..=2.0).contains(&pen.middle_gain));
        let mut pose = Phase::start(pen);
        let mut nominal = Phase::start(Pen::default());
        let mut path = Vec::new();
        let mut reference = Vec::new();
        let mut drop_at = None;
        for (index, cmd) in commands().into_iter().enumerate() {
            let (end, touch) = if drop_at.is_none() {
                pose.step(pen, cmd)
            } else {
                (pose, [Touch::default(); 3])
            };
            let (next, contacts) = nominal.step(Pen::default(), cmd);
            let current = pose.rod(pen);
            let basis = nominal.rod(Pen::default());
            // Do not continue applying planned forces to an unreachable barrel.
            // Off-plan trials switch to ballistic flight after the first lost grip.
            if drop_at.is_none()
                && contacts.iter().enumerate().any(|(d, hit)| {
                    if hit.force == 0. {
                        return false;
                    }
                    let pad = hit.pad(basis, d);
                    let r = pad - current.center;
                    let gap = (r - current.axis * r.dot(current.axis)).length()
                        - if d == 0 { 14.5 } else { 13.4 };
                    !(-3.5..=0.65).contains(&gap)
                })
            {
                drop_at = Some(index);
            }
            path.push(Sample { pose, touch });
            reference.push(Sample {
                pose: nominal,
                touch: contacts,
            });
            if drop_at.is_none() {
                pose = end;
            }
            nominal = next;
        }
        // The closing pads must actually bracket the shaft. Reject any catch
        // with a remaining slip speed above 30 mm/s or turn rate above 0.5 rad/s.
        let caught = reference
            .last()
            .unwrap()
            .touch
            .iter()
            .enumerate()
            .all(|(d, hit)| {
                let pad = hit.pad(nominal.rod(Pen::default()), d);
                let rod = pose.rod(pen);
                let r = pad - rod.center;
                let gap =
                    (r - rod.axis * r.dot(rod.axis)).length() - if d == 0 { 14.5 } else { 13.4 };
                (-3.5..=0.65).contains(&gap)
            });
        if drop_at.is_none()
            && (!caught || pose.velocity.length() > 0.03 || pose.rate.hypot(pose.tilt_rate) > 0.005)
        {
            drop_at = Some(N);
        }
        path.push(Sample {
            pose,
            touch: path.last().unwrap().touch,
        });
        reference.push(Sample {
            pose: nominal,
            touch: reference.last().unwrap().touch,
        });
        let mut trial = Self {
            tick: 0,
            rod: pose.rod(pen),
            hits: [Contact::default(); 3],
            path,
            reference,
            drop_at,
            pen,
            pads: [V::ZERO; 3],
            released: false,
        };
        trial.seek(0);
        trial
    }
    fn sample(path: &[Sample], t: f64) -> Sample {
        let u = t.clamp(0., N as f64);
        let i = (u as usize).min(N - 1);
        let (a, b) = (path[i], path[i + 1]);
        let pose = a.pose.interpolate(b.pose, u - i as f64);
        let touch = path[(u as usize).min(N - 1)].touch;
        Sample { pose, touch }
    }
    fn goal(&self, t: f64, d: usize) -> V {
        let frame = Self::sample(&self.reference, t);
        if frame.touch[d].force > 0. {
            return frame.touch[d].pad(frame.pose.rod(Pen::default()), d);
        }
        let (leave, land, away) = if d == 1 {
            (1., 34., V::new(17., 53., -16.))
        } else {
            (8., 41., V::new(-21., 35., -15.))
        };
        let from = self.goal(leave, d);
        let to = self.goal(land, d);
        let open = ease(leave, leave + 8., t);
        let close = ease(land - 7., land, t);
        let clearance = if d == 2 {
            -V::X * 5.5 * ease(8., 9., t) * (1. - ease(10., 16., t))
                + V::Y * 7.4 * ease(35., 39., t) * (1. - ease(39., 41., t))
        } else {
            V::ZERO
        };
        let sweep = if d == 1 {
            V::new(6., 5., -9.) * ease(6., 21., t) - V::new(3., 6., -1.) * ease(20., 32., t)
        } else {
            V::new(-1., -3., -1.) * ease(11., 24., t) + V::new(1., 3., 1.) * ease(24., 38., t)
        };
        clearance
            + from.lerp(ORIGIN + away + sweep, open).lerp(to, close)
            + V::Y
                * (if d == 1 { 7. } else { 2. })
                * ease(leave, leave + 2., t)
                * (1. - ease(leave + 2., leave + 8., t))
    }
    pub fn seek(&mut self, tick: u64) {
        self.tick = tick;
        let t = tick as f64 / TICKS as f64 - START as f64;
        self.pads = std::array::from_fn(|d| {
            self.goal(t.floor(), d)
                .lerp(self.goal(t.floor() + 1., d), t - t.floor())
        });
        self.released = false;
        if let Some(at) = self.drop_at.filter(|i| t >= *i as f64) {
            self.released = true;
            let dt = (t - at as f64) * 0.01;
            self.hits = [Contact::default(); 3];
            self.rod = self.path[at].pose.rod(self.pen);
            self.rod.center += dt * self.rod.velocity - 4905. * dt * dt * V::Z;
            self.rod.velocity -= 9810. * dt * V::Z;
            self.rod.axis = Q::from_scaled_axis(self.rod.omega * dt) * self.rod.axis;
            return;
        }
        if (t < 0. || t > N as f64) && self.drop_at.is_none() {
            self.handle(t);
            return;
        }
        let frame = Self::sample(&self.path, t);
        self.rod = frame.pose.rod(self.pen);
        self.hits = std::array::from_fn(|d| frame.touch[d].contact(self.rod, d));
    }
    pub fn skeleton(&self) -> Skeleton {
        let time = self.tick as f64 / TICKS as f64 - START as f64;
        let release = ease(-15., 2., time) * (1. - ease(26., 41., time));
        let walk = ease(43., 62., time) * (1. - ease(103., 128., time));
        let mut pose = State::default();
        if self.drop_at.is_none() {
            pose.active.roll = crate::regrip::roll(time) / 1.32;
            pose.active.wrist = -0.212 * ease(1., 13., time) * (1. - ease(13., 27., time));
        }
        pose.active.opposition =
            0.77 + 0.09 * ease(0., 13., time) * (1. - ease(26., 43., time)) + 0.09 * walk;
        pose.active.spread = -0.55;
        pose.angles[2] = [0.67, 0.63, 0.29];
        pose.angles[3] = [
            0.74 - 0.52 * release - 0.44 * walk,
            1.48 - 0.12 * release,
            0.96,
        ];
        pose.angles[4] = [
            0.21 - 0.20 * release - 0.09 * walk,
            1.50 - 0.13 * release,
            0.95,
        ];
        let mut rig = Skeleton::new(Body::default(), &pose);
        for (d, &pad) in self.pads.iter().enumerate() {
            reach(&mut rig, d, pad);
        }
        rig
    }
    /// Lateral compression of the finger pulp around a cylindrical shaft.
    /// Retain a finite patch at the actual contact, with a load-dependent area.
    pub fn vertices(&self, skin: &Surface) -> Vec<V> {
        let rig = self.skeleton();
        if self.released {
            return skin.deform(&rig);
        }
        ContactPose {
            rod: self.rod,
            barrel: self.barrel(),
            pads: self.pads,
            hits: self.hits,
        }
        .vertices(skin, &rig)
    }
    pub fn barrel(&self) -> V {
        self.rod.center - self.pen.balance_mm * self.rod.axis
    }
}

/// Wrench exerted by the barrel on one digit, in the world frame.
/// Moments are about the three successive joint centres, in N mm.
/// This is the external load alone, excluding finger inertia and passive torques.
#[derive(Clone, Copy, Debug)]
pub struct DigitLoad {
    pub point: V,
    pub force: V,
    pub moments: [V; 3],
}

impl Trial {
    pub fn reactions(&self) -> [DigitLoad; 3] {
        let hand = self.skeleton();
        std::array::from_fn(|i| {
            let contact = self.hits[i];
            let force = -contact.force;
            DigitLoad {
                point: contact.point,
                force,
                moments: std::array::from_fn(|joint| {
                    (contact.point - hand.fingers[i].joint[joint]).cross(force)
                }),
            }
        })
    }
}

pub(crate) struct ContactPose {
    pub rod: Rod,
    pub barrel: V,
    pub pads: [V; 3],
    pub hits: [Contact; 3],
}
impl ContactPose {
    pub fn vertices(&self, skin: &Surface, rig: &Skeleton) -> Vec<V> {
        let mut pts = skin.deform(rig);
        let axis = self.rod.axis;
        let barrel = self.barrel;
        let radial = |p: V| {
            let v = p - barrel;
            v - axis * v.dot(axis).clamp(-73., 73.)
        };
        for d in 0..3 {
            let hit = self.hits[d];
            if hit.force.length_squared() < 1e-10 {
                continue;
            }
            let pad = self.pads[d];
            let pressure = hit.compression.min(1.5);
            let mut lowest = 99f64;
            for (v, p) in skin.rest.iter().zip(&pts) {
                if v.weights[d] > 0.84 && p.distance_squared(pad) < 400. {
                    lowest = lowest.min(radial(*p).length() - 5.);
                }
            }
            // At the thumb dorsum the nearest point to the barrel may be
            // near the IP joint. Fit the pulp locally around the loaded site.
            let roll = (hit.point - pad).normalize();
            let dorsal = if d == 0 { ease(0.67, 0.84, roll.z) } else { 0. };
            let mut local = 99.0_f64;
            for (v, p) in skin.rest.iter().zip(&pts) {
                if v.weights[d] > 0.84 && p.distance_squared(pad) < 400. {
                    local =
                        local.min(radial(*p).length() - 5. + 0.12 * p.distance_squared(hit.point));
                }
            }
            let advance = (lowest + 0.66 + pressure * 0.88 + dorsal * (local - lowest).min(3.6))
                .clamp(-2., 5.3);
            let normal = roll;
            for (v, p) in skin.rest.iter().zip(&mut pts) {
                if v.weights[d] < 0.84 {
                    continue;
                }
                let delta = *p - pad;
                let f = ease(22., 11., delta.length()) * ease(-4., 4., delta.dot(normal));
                let tangent = delta - normal * delta.dot(normal);
                *p += f * (normal * advance + tangent * pressure * 0.043);
            }
        }
        for d in 0..3 {
            let outward = radial(self.pads[d]).normalize_or_zero();
            for (v, p) in skin.rest.iter().zip(&mut pts) {
                if v.weights[d] < 0.75 {
                    continue;
                }
                let extra = if d == 0 {
                    ease(0.3, 0.9, v.nail as f64) * 0.81
                } else {
                    0.
                };
                let v = radial(*p);
                if v.length() < 6.8 {
                    let n = (outward + v.normalize_or_zero() * 0.66).normalize_or_zero();
                    *p += n * (5.08 + extra - v.dot(n)).max(0.);
                }
            }
        }
        // Project the subdivision limit points, not the sparse cage vertices.
        // The one-ring limit mask of a regular Catmull-Clark patch is [1,4,1]²/36.
        let mut ring = vec![(V::ZERO, 0.0); pts.len()];
        for _ in 0..3 {
            ring.fill((V::ZERO, 0.0));
            for face in &skin.faces {
                for j in 0..4 {
                    let id = face[j] as usize;
                    ring[id].0 +=
                        4. * pts[face[(j + 1) % 4] as usize] + pts[face[(j + 2) % 4] as usize];
                    ring[id].1 += 1.;
                }
            }
            for d in 0..3 {
                let mut best = 99.;
                let mut site = V::ZERO;
                for (i, &p) in pts.iter().enumerate() {
                    if skin.rest[i].weights[d] < 0.80 || p.distance_squared(self.pads[d]) > 1000. {
                        continue;
                    }
                    let (v, n) = ring[i];
                    let limit = (p * n * n + v) / (n * (n + 5.));
                    let distance = radial(limit).length();
                    if distance < best {
                        best = distance;
                        site = limit;
                    }
                }
                let active = self.hits[d].compression > 0.;
                let delta = if active {
                    5.055 - best
                } else {
                    (5.5 - best).max(0.)
                };
                let offset = radial(site).normalize_or_zero() * delta.clamp(-1.4, 1.8);
                for (v, p) in skin.rest.iter().zip(&mut pts) {
                    if v.weights[d] > 0.7 {
                        *p += offset * ease(11., 3., site.distance(*p));
                    }
                }
            }
        }
        let excessive = skin.faces.iter().any(|face| {
            let [a, b, c, d] = face.map(|i| i as usize);
            let r = |i: usize| skin.rest[i].p;
            let area = (pts[c] - pts[a]).cross(pts[d] - pts[b]).length();
            let rest = (r(c) - r(a)).cross(r(d) - r(b)).length();
            area > 1.515 * rest || area < 0.64 * rest
        });
        if excessive {
            crate::strain::limit(&skin.faces, &skin.rest, &mut pts, 1.);
        }
        pts
    }
}
