use crate::ease;
/// Fixed integration rate, independent of the presentation frame rate.
pub const DT: f64 = 1. / 2400.;
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub(crate) scale: f64,
    pub(crate) build: f64,
}
impl Default for Body {
    fn default() -> Self {
        Self {
            scale: 1.,
            build: 0.,
        }
    }
}
impl Body {
    pub fn new(size: f64, build: f64) -> Option<Self> {
        ((0.85..=1.15).contains(&size) && (-1.0..=1.0).contains(&build))
            .then_some(Self { scale: size, build })
    }
    pub fn size(self) -> f64 {
        self.scale
    }
    pub fn strength(self) -> f64 {
        self.scale.powi(2) * (1. + 0.22 * self.build)
    }
}
/// Signed excitation of opposing groups, thumb first. Wrist flexion is positive.
#[derive(Clone, Copy, Default, Debug)]
pub struct Drive {
    pub wrist: f64,
    pub roll: f64,
    pub spread: f64,
    pub opposition: f64,
    pub curl: [f64; 5],
    pub effort: f64,
    /// Additional local torque demand, normalized, MCP/PIP/DIP or CMC/MCP/IP.
    pub fine: [[f64; 3]; 5],
}
#[derive(Clone, Debug, Default)]
pub struct State {
    pub tick: u64,
    pub angles: [[f64; 3]; 5],
    pub velocity: [[f64; 3]; 5],
    pub tension: [[f64; 2]; 5],
    pub active: Drive,
}
fn follow(a: &mut f64, b: f64, rate: f64) {
    *a += (b.clamp(-1., 1.) - *a) * rate;
}
impl State {
    pub fn time(&self) -> f64 {
        self.tick as f64 * DT
    }
    pub fn step(&mut self, body: Body, input: Drive, external: [[f64; 3]; 5]) {
        let a = &mut self.active;
        let r = DT / 0.028;
        follow(&mut a.wrist, input.wrist, r);
        follow(&mut a.roll, input.roll, r);
        follow(&mut a.spread, input.spread, r);
        follow(&mut a.opposition, input.opposition, r);
        follow(&mut a.effort, input.effort, r);
        let q = self.angles;
        for d in 0..5 {
            follow(&mut a.curl[d], input.curl[d], r);
            let thumb = d == 0;
            let moment = if thumb { [7., 8., 5.] } else { [10., 8., 5.] };
            // Opposed length-sensitive musculotendon paths. Wrist extension
            // stretches the flexor. The active group shifts the unloaded equilibrium.
            let travel = moment.iter().zip(q[d]).map(|(m, x)| m * x).sum::<f64>();
            let excursion = if thumb { 14. } else { 24. };
            let stretch = excursion * a.curl[d] - travel - if thumb { 4. } else { 13. } * a.wrist;
            let preload = 0.6 + 1.8 * a.effort.max(0.);
            let gain = body.strength();
            let k = 0.27 + 0.11 * a.effort;
            let flex = gain * (preload + k * stretch).max(0.);
            let ext = gain * (preload - k * stretch).max(0.);
            self.tension[d] = [flex, ext];
            for j in 0..3 {
                follow(&mut a.fine[d][j], input.fine[d][j], r);
                let x = q[d][j];
                let v = self.velocity[d][j];
                let target = if thumb {
                    [0.24, 0.68, 0.72]
                } else {
                    [0.99, 1.20, 0.70]
                };
                let stiffness = [58., 44., 34.][j] * (1. + 0.5 * a.effort) * gain;
                let local = stiffness * (target[j] * a.curl[d] + a.fine[d][j] * 0.9 - x);
                let mut link = 0.;
                if d >= 2 {
                    link += 4. * (q[d - 1][j] - x)
                }
                if (1..4).contains(&d) {
                    link += 4. * (q[d + 1][j] - x)
                }
                if !thumb && j == 2 {
                    link += 10. * (q[d][1] * 0.60 - x);
                }
                let inertia = [0.047, 0.022, 0.012][j] * body.scale.powi(5);
                let damping =
                    1.65 * (inertia * (stiffness + k * moment[j] * moment[j] * gain)).sqrt();
                let torque = body.scale * (moment[j] * (flex - ext) + local + link)
                    + external[d][j]
                    - damping * v;
                let vel = v + DT * torque / inertia;
                let next = x + vel * DT;
                let min = if thumb {
                    [-0.24, -0.25, -0.38]
                } else {
                    [-0.42, -0.22, -0.30]
                };
                self.angles[d][j] = next.clamp(min[j], [1.36, 1.53, 1.04][j]);
                self.velocity[d][j] = if self.angles[d][j] != next { 0. } else { vel };
            }
        }
        self.tick += 1;
    }
    pub fn advance(&mut self, body: Body, tick: u64, signal: impl Fn(f64) -> Drive) {
        assert!(
            tick >= self.tick,
            "restore an earlier checkpoint before seeking backwards"
        );
        while self.tick < tick {
            self.step(body, signal(self.time()), [[0.; 3]; 5]);
        }
    }
}
/// Six second shot: passive extension, active opening, sequential flexion, release.
pub fn study(t: f64) -> Drive {
    let pulse = |s: f64, a: f64, b: f64, e: f64| ease(s, a, t) * (1. - ease(b, e, t));
    let wrist = -0.69 * pulse(0.22, 1.33, 2.16, 3.20) + 0.14 * pulse(3., 4.12, 4.38, 5.82);
    let open = pulse(1.38, 2.16, 2.52, 3.4);
    let grasp = pulse(2.88, 4.02, 4.24, 5.63);
    let mut a = Drive {
        wrist,
        roll: -0.25 + 0.86 * pulse(0.35, 2.35, 2.63, 4.75) - 0.32 * pulse(3., 4.6, 4.69, 5.98),
        spread: 0.27 * open - 0.57 * grasp,
        opposition: 0.19 - 0.14 * open + 0.69 * grasp,
        effort: 0.45 * open + 0.54 * grasp,
        ..Drive::default()
    };
    a.curl[0] = 0.15 + 0.31 * grasp - 0.23 * open;
    for (d, value) in a.curl.iter_mut().enumerate().skip(1) {
        let n = (4 - d) as f64;
        *value = -0.27 * open
            + (0.84 - n * 0.107)
                * pulse(
                    2.65 + n * 0.16,
                    3.63 + n * 0.17,
                    4.14 + n * 0.04,
                    5.32 + n * 0.15,
                );
    }
    a
}
