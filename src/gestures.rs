//! Reference sequence in seconds. Thumb out, index out, then index and middle out.
use crate::{Body, Skeleton, State};
pub fn pose(seconds: f64) -> Skeleton {
    let t = seconds * 24.;
    let ramp = |a: f64, b: f64| {
        let x = ((t - a) / (b - a)).clamp(0., 1.);
        x * x * (3. - 2. * x)
    };
    let mut pose = State::default();
    let close = ramp(5., 29.) - ramp(93., 116.);
    pose.active.opposition = 0.12 + 0.10 * (ramp(13., 28.) - ramp(35., 46.));
    pose.active.spread = 0.37 - 0.88 * close + 0.91 * (ramp(46., 65.) - ramp(72., 90.));
    pose.angles[0] = [0.03 * close, 0.08 * close, 0.1 * close];
    for (d, angles) in pose.angles.iter_mut().enumerate().skip(1) {
        let a = close
            - match d {
                1 => ramp(39., 53.) - ramp(75., 88.),
                2 => ramp(55., 68.) - ramp(76., 87.),
                _ => 0.,
            };
        *angles = [
            0.03 + (0.96 + 0.025 * d as f64) * a,
            0.04 + 1.30 * a,
            0.015 + 0.74 * a,
        ];
    }
    Skeleton::new(Body::default(), &pose)
}
/// Palm view with the fingers held nearly open. Isolate basal rotation.
pub fn opposition(seconds: f64) -> Skeleton {
    let a = crate::ease(0.3, 1.85, seconds) * (1. - crate::ease(2.35, 3.95, seconds));
    let mut pose = State::default();
    pose.active.opposition = 0.03 + 0.93 * a;
    pose.active.spread = 0.13 - 0.28 * a;
    pose.angles[0] = [0.31 * a, 0.31 * a, 0.18 * a];
    for (d, f) in pose.angles.iter_mut().enumerate().skip(1) {
        *f = [
            0.03 + 0.045 * d as f64 * a,
            0.10 + 0.053 * d as f64 * a,
            0.06 + 0.04 * a,
        ];
    }
    Skeleton::new(Body::default(), &pose)
}
