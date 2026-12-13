//! Compare the same inverse-dynamics command on different physical pens.
use hand_motion::{trick::Trial, Pen};
fn main() {
    for pen in [
        Pen::default(),
        Pen {
            mass_g: 18.,
            ..Pen::default()
        },
        Pen {
            balance_mm: -5.,
            ..Pen::default()
        },
        Pen {
            middle_gain: 0.,
            ..Pen::default()
        },
    ] {
        let mut t = Trial::new(pen);
        let mut yaw = 0.;
        let mut last = t.rod.axis;
        let mut end = 0.;
        for i in 0..hand_motion::regrip::FRAMES as u64 {
            t.seek(i * 24);
            if t.released {
                break;
            }
            let v = t.rod.axis;
            yaw += last.cross(v).z.atan2(last.x * v.x + last.y * v.y);
            end = i as f64 * 0.01;
            last = v;
        }
        println!(
            "{pen:?} | contact until {end:.2}s | {:.2}° | lost contact: {}",
            yaw.to_degrees(),
            t.released
        );
    }
}
