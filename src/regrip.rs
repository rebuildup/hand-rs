//! Constrained motion outside the dynamic throw. Distances are measured from
//! the thumb along the shaft, so moving the grip is independent of rod spin.
use crate::{ease, throw::Touch, trick::Trial, Pen, Q, V};
pub const FRAMES: usize = 187;

fn hump(t: f64, a: f64, b: f64, c: f64, d: f64) -> f64 {
    ease(a, b, t) * (1. - ease(c, d, t))
}
pub(crate) fn roll(t: f64) -> f64 {
    -0.345 * (1. - ease(-22., -5., t)) + 0.355 * hump(t, -19., -6., -5., 0.)
        - 0.435 * hump(t, 43., 73., 86., 119.)
        - 0.345 * ease(99., 143., t)
        + 0.041 * hump(t, 129., 139., 140., 161.)
}
struct Grip {
    axis: V,
    center: V,
    pads: [V; 3],
    touch: [Touch; 3],
}
impl Trial {
    fn hold(&self, t: f64) -> Grip {
        let first = self.path[0].touch;
        let final_grip = self.path.last().unwrap().touch;
        let caught = t >= 43.;
        let phase = if caught { t - 43. } else { 0. };
        let lift = hump(phase, 0., 41., 45., 79.);
        let tip = hump(phase, 1., 30., 37., 70.);
        let follow = hump(phase, 27., 53., 54., 86.);
        let start = if caught { 0. } else { 1. };
        let feed = start
            + 0.32 * ease(10., 39., phase)
            + 0.53 * ease(43., 69., phase)
            + 0.15 * ease(66., 97., phase);
        let q = Q::from_rotation_z(0.38 * lift - 0.07 * hump(phase, 72., 88., 89., 113.))
            * Q::from_rotation_y(0.08 * tip)
            * Q::from_rotation_x(-0.12 * follow);
        let axis = q * V::X;
        let anchor = crate::throw::ORIGIN
            + V::new(3. * lift, -4. * tip, -4. * lift)
            + V::new(-2., 2., 1.) * hump(phase, 55., 75., 79., 107.);
        let loosen = hump(phase, 10., 30., 38., 56.);
        let walk = hump(phase, 36., 54., 58., 78.);
        let shifts = [0., -5.7 * lift + 3. * walk, -3. * loosen + 8. * walk];
        let extra = [0., 1.8 * hump(phase, 58., 68., 69., 77.), 6.5 * loosen];
        let touch = std::array::from_fn(|i| {
            let a = final_grip[i];
            let b = first[i];
            let mix = [
                feed,
                start + ease(24., 74., phase),
                start + ease(40., 92., phase),
            ][i];
            let scale = match i {
                1 => 1. - 0.33 * loosen,
                2 => 1. - loosen,
                _ => 1.,
            };
            let load = if extra[i] > 0.45 {
                0.
            } else {
                scale * ease(0.45, 0., extra[i])
            };
            Touch {
                normal: q * a.normal.lerp(b.normal, mix).normalize(),
                axial: a.axial + (b.axial - a.axial) * feed + shifts[i],
                force: load * (a.force + (b.force - a.force) * mix),
                friction: load * (a.friction + (b.friction - a.friction) * mix),
            }
        });
        let mut r = self.path[0].pose.rod(Pen::default());
        r.axis = axis;
        r.center = anchor - touch[0].axial * axis
            + touch[0].normal * (14.5 - 0.095 * touch[0].force / 1.2 * 10.);
        let pads = std::array::from_fn(|i| touch[i].pad(r, i) - extra[i] * touch[i].normal);
        let rot = Q::from_rotation_y(roll(t));
        Grip {
            axis: rot * axis,
            center: rot * r.center,
            pads: pads.map(|p| rot * p),
            touch: touch.map(|a| Touch {
                normal: rot * a.normal,
                ..a
            }),
        }
    }
    pub(crate) fn handle(&mut self, t: f64) {
        let g = self.hold(t);
        self.rod.axis = g.axis;
        self.rod.center = g.center;
        self.pads = g.pads;
        self.hits = std::array::from_fn(|i| g.touch[i].contact(self.rod, i));
        let l = self.hold(t - 0.001);
        let r = self.hold(t + 0.001);
        self.rod.velocity = (r.center - l.center) * 50000.;
        self.rod.omega = g.axis.cross(r.axis - l.axis) * 50000.;
        // Inverse dynamics for the constrained preparation and feed. Use
        // central differences in seconds. Moment arms are scaled by 25 mm
        // to solve force and moment residuals with comparable weights.
        let required =
            self.pen.mass_g * 1e-6 * ((l.center + r.center - 2. * g.center) * 1e10 + V::Z * 9810.);
        let torque =
            0.0012 * self.pen.inertia() * 1e10 * g.axis.cross(l.axis + r.axis - 2. * g.axis);
        let arm = self.hits.map(|h| (h.point - g.center) / 25.);
        let prior = self.hits.map(|h| h.force);
        let blend = if t < 0. {
            ease(0., -3., t)
        } else {
            ease(43., 46., t)
        };
        for _ in 0..60 {
            let mut residual = required;
            let mut moment = torque / 25.;
            for (hit, lever) in self.hits.iter().zip(arm) {
                residual -= hit.force;
                moment -= lever.cross(hit.force);
            }
            for (i, hit) in self.hits.iter_mut().enumerate() {
                let touch = g.touch[i];
                if touch.force <= 0. {
                    continue;
                }
                let proposal = hit.force
                    + 0.11 * (residual + moment.cross(arm[i]) + 0.008 * (prior[i] - hit.force));
                let normal = proposal
                    .dot(touch.normal)
                    .clamp(0.42 * touch.force, 1.85 * touch.force);
                let tangent = proposal
                    .reject_from_normalized(touch.normal)
                    .clamp_length_max(0.52 * normal);
                hit.force = normal * touch.normal + tangent;
            }
        }
        for (i, hit) in self.hits.iter_mut().enumerate() {
            let mut touch = g.touch[i];
            if touch.force <= 0. {
                continue;
            }
            let force = prior[i].lerp(hit.force, blend);
            touch.force = force.dot(touch.normal);
            let adjusted = touch.contact(self.rod, i);
            self.pads[i] += touch.normal * (adjusted.compression - hit.compression);
            *hit = crate::pen::Contact { force, ..adjusted };
        }
    }
}
