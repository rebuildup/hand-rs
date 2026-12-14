//! Replay the v0.1 study to isolate the effect of the deformation changes.
use hand_motion::*;
fn ease(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
use std::{
    env,
    fs::File,
    io::{BufWriter, Write},
};
fn main() -> std::io::Result<()> {
    let args: Vec<_> = env::args().collect();
    let fps: usize = args.get(2).map_or(24, |x| x.parse().unwrap());
    let mut o = BufWriter::new(File::create(&args[1])?);
    let mut state = State::default();
    let skin = Surface::default();
    let body = Body::default();
    for _ in 0..1400 {
        state.step(body, study(0.), [[0.; 3]; 5]);
    }
    state.tick = 0;
    for frame in 0..fps * 6 {
        state.advance(body, ((frame * 2400) / fps) as u64, study);
        let s = Skeleton::new(body, &state);
        if frame % fps == 0 {
            eprintln!(
                "{} {:?} pads {:?}",
                frame,
                state.angles[1],
                s.fingers.map(|f| f.joint[3].to_array().map(|x| x as i32))
            );
        }
        for v in skin.deform(&s) {
            for a in v.to_array() {
                o.write_all(&(a as f32).to_le_bytes())?;
            }
        }
    }
    o.flush()
}

fn study(t: f64) -> Drive {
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
