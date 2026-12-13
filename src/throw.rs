//! Forward integration. The offline optimizer exports finger wrenches in
//! shaft coordinates. No sampled COM, angles, speeds or rotation targets.
use crate::{
    pen::{Contact, Rod},
    V,
};
pub const N: usize = 32;
pub const START: usize = 22;
pub const TICKS: usize = 24;
pub const ORIGIN: V = V::new(34., 98., 57.);
#[derive(Copy, Clone, Debug)]
pub struct Pen {
    pub mass_g: f64,
    pub balance_mm: f64,
    pub middle_gain: f64,
}
impl Default for Pen {
    fn default() -> Self {
        Self {
            mass_g: 12.,
            balance_mm: 4.,
            middle_gain: 1.,
        }
    }
}
impl Pen {
    pub fn inertia(&self) -> f64 {
        // 10 mm, 10 ms and 12 g as units. Nominal radius of gyration 43.13 mm.
        self.mass_g / 12. * (18.76 - (self.balance_mm / 10.).powi(2))
    }
}
#[derive(Clone, Copy, Default)]
pub struct Phase {
    pub com: V,
    pub velocity: V,
    pub yaw: f64,
    pub pitch: f64,
    pub rate: f64,
    pub tilt_rate: f64,
}
#[derive(Clone, Copy, Default)]
pub struct Touch {
    pub normal: V,
    pub axial: f64,
    pub force: f64,
    pub friction: f64,
}
pub type Command = [[f64; 4]; 3];
pub fn commands() -> Vec<Command> {
    include_str!("../assets/forces.csv")
        .lines()
        .map(|l| {
            let mut x = l.split(',').map(|s| s.parse::<f64>().unwrap());
            std::array::from_fn(|_| std::array::from_fn(|_| x.next().unwrap()))
        })
        .collect()
}
impl Phase {
    pub fn start(pen: Pen) -> Self {
        let normal = V::new(0., 0.71_f64.cos(), 0.71_f64.sin());
        Self {
            com: normal * (1.45 - 0.095 * 0.51) + V::X * (-1.82 + (pen.balance_mm - 4.) / 10.),
            ..Self::default()
        }
    }
    pub fn basis(self) -> [V; 3] {
        let (s, c) = self.yaw.sin_cos();
        let (t, b) = self.pitch.sin_cos();
        let u = V::new(c * b, s * b, t);
        let e = V::new(-s, c, 0.);
        [u, e, u.cross(e)]
    }
    pub fn rod(self, pen: Pen) -> Rod {
        let mut r = Rod::new(ORIGIN + 10. * self.com);
        r.velocity = self.velocity * 1000.;
        let [u, e, _] = self.basis();
        r.axis = u;
        r.omega = (V::Z * self.rate - e * self.tilt_rate) * 100.;
        r.mass = pen.mass_g / 1000.;
        r
    }
    pub fn interpolate(self, b: Self, t: f64) -> Self {
        let mix = |x: f64, y: f64| x + (y - x) * t;
        Self {
            com: self.com.lerp(b.com, t),
            velocity: self.velocity.lerp(b.velocity, t),
            yaw: mix(self.yaw, b.yaw),
            pitch: mix(self.pitch, b.pitch),
            rate: mix(self.rate, b.rate),
            tilt_rate: mix(self.tilt_rate, b.tilt_rate),
        }
    }
    pub fn step(self, pen: Pen, drive: Command) -> (Self, [Touch; 3]) {
        let mut end = self;
        let mut hits = [Touch::default(); 3];
        // Implicit midpoint on the tangent plane of the unit axis.
        for _ in 0..24 {
            let m = self.interpolate(end, 0.5);
            let [u, e, h] = m.basis();
            let mut force = V::ZERO;
            let mut moment = V::ZERO;
            for (d, [s, phi, f, fr]) in drive.into_iter().enumerate() {
                let gain = if d == 2 { pen.middle_gain } else { 1. };
                let arm = s - (pen.balance_mm - 4.) / 10.;
                let n = e * phi.cos() + h * phi.sin();
                force += gain * (n * f + u * fr);
                moment += gain * (arm * f + 0.5 * fr) * n;
                hits[d] = Touch {
                    normal: n,
                    axial: arm * 10.,
                    force: f * gain * 1.2,
                    friction: fr * gain * 1.2,
                };
            }
            let (sn, cs) = m.pitch.sin_cos();
            end.velocity = self.velocity + force * (12. / pen.mass_g) - V::Z * 0.0981;
            end.com = self.com + (end.velocity + self.velocity) * 0.5;
            end.rate = self.rate
                + moment.dot(e) / (pen.inertia() * cs)
                + 2. * sn / cs * m.rate * m.tilt_rate;
            end.tilt_rate =
                self.tilt_rate + moment.dot(h) / pen.inertia() - sn * cs * m.rate * m.rate;
            end.yaw = self.yaw + (self.rate + end.rate) * 0.5;
            end.pitch = self.pitch + (self.tilt_rate + end.tilt_rate) * 0.5;
        }
        (end, hits)
    }
}
impl Touch {
    pub fn pad(self, r: Rod, d: usize) -> V {
        let distance = if d == 0 { 14.5 } else { 13.4 };
        r.center + self.axial * r.axis - (distance - 0.095 * self.force / 1.2 * 10.) * self.normal
    }
    pub fn contact(self, r: Rod, d: usize) -> Contact {
        if self.force <= 0. {
            return Contact::default();
        }
        let depth = self.force * 0.95 / 1.2;
        let area = std::f64::consts::PI * depth * ((if d == 0 { 19. } else { 16.8 }) - depth);
        Contact {
            force: self.force * self.normal + self.friction * r.axis,
            point: r.center + self.axial * r.axis - 5. * self.normal,
            compression: depth,
            area,
            pressure: self.force * 1e6 / area,
        }
    }
}
