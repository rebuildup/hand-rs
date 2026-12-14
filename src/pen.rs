//! A freely moving cylindrical rod in contact with compliant spherical pads.
//! Positions in mm, force in N, mass in kg, angular velocity in rad/s.
use crate::{DT, Q, V};
#[derive(Clone, Copy, Debug)]
pub struct Rod {
    pub center: V,
    pub velocity: V,
    pub axis: V,
    pub omega: V,
    pub length: f64,
    pub radius: f64,
    pub mass: f64,
}
#[derive(Clone, Copy, Debug)]
pub struct Pad {
    pub pos: V,
    pub speed: V,
    pub radius: f64,
}
#[derive(Default, Clone, Copy, Debug)]
pub struct Contact {
    pub force: V,
    pub point: V,
    pub compression: f64,
    pub area: f64,
    pub pressure: f64,
}
impl Rod {
    pub fn new(center: V) -> Self {
        Self {
            center,
            velocity: V::ZERO,
            axis: V::Y,
            omega: V::ZERO,
            length: 148.,
            radius: 5.,
            mass: 0.012,
        }
    }
    pub fn step<const N: usize>(&mut self, pads: &[Pad; N]) -> [Contact; N] {
        self.subdivide(pads, 16)
    }
    /// The input pads give end-of-step position and velocity in mm/s.
    /// Resolve the low axial inertia with short linear sweeps within each tick.
    pub fn subdivide<const N: usize>(&mut self, pads: &[Pad; N], count: u32) -> [Contact; N] {
        assert!(count > 0);
        let dt = DT / count as f64;
        let mut result = [Contact::default(); N];
        for i in 0..count {
            let interpolated = pads.map(|mut pad| {
                pad.pos -= pad.speed * ((count - i - 1) as f64 * dt);
                pad
            });
            result = self.substep(&interpolated, dt);
        }
        result
    }
    fn substep<const N: usize>(&mut self, pads: &[Pad; N], dt: f64) -> [Contact; N] {
        let mut net = V::new(0., 0., -9.81 * self.mass);
        let mut torque = V::ZERO;
        let hits = std::array::from_fn(|i| {
            let p = pads[i];
            let axial = (p.pos - self.center)
                .dot(self.axis)
                .clamp(-self.length / 2., self.length / 2.);
            let sep = self.center + self.axis * axial - p.pos;
            let depth = self.radius + p.radius - sep.length();
            if depth <= 0. {
                return Contact::default();
            }
            let normal = sep.normalize_or_zero();
            let lever = self.axis * axial - normal * self.radius;
            let rel = self.velocity + self.omega.cross(lever) - p.speed;
            let vn = rel.dot(normal);
            let slip = rel - vn * normal;
            let load = (1.10 * depth - 0.0038 * vn).max(0.);
            let force = (normal - 0.54 * slip / (slip.length_squared() + 64.).sqrt()) * load;
            net += force;
            torque += lever.cross(force);
            let area = std::f64::consts::PI * depth * (2. * p.radius - depth).max(0.01);
            Contact {
                force,
                point: self.center + lever,
                compression: depth,
                area,
                pressure: load * 1e6 / area,
            }
        });
        self.velocity += net * (1000. * dt / self.mass);
        self.center += self.velocity * dt;
        let parallel = self.mass * self.radius.powi(2) * 0.5;
        let transverse = self.mass * (self.length.powi(2) / 12. + self.radius.powi(2) * 0.25);
        let momentum = self.omega * transverse
            + self.axis * self.axis.dot(self.omega) * (parallel - transverse)
            + torque * (dt * 1000.);
        let w = momentum / transverse;
        self.axis = (Q::from_scaled_axis(w * dt) * self.axis).normalize();
        self.omega = w + self.axis * momentum.dot(self.axis) * (1. / parallel - 1. / transverse);
        hits
    }
}
