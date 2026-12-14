//! Close around the palm, release the thumb, point, extend two fingers, reopen.
use crate::{ease, Body, Skeleton, State, Q};
pub fn pose(seconds: f64) -> Skeleton {
    let frame = seconds * 24.;
    let close = ease(3., 27., frame) * (1. - ease(94., 118., frame));
    let wrap = ease(16., 31., frame) * (1. - ease(36., 47., frame));
    let mut s = State::default();
    s.active.opposition = 0.10 + 0.755 * wrap;
    s.active.spread = 0.34 - 0.78 * close;
    s.angles[0] = [0.09 * wrap, 0.90 * wrap, 1.34 * wrap];
    let bend = [
        [1.394, 1.51, 1.15],
        [1.639, 1.60, 1.20],
        [1.225, 1.46, 0.91],
        [1.508, 1.52, 1.14],
    ];
    let mut amount = [0.; 4];
    for i in 0..4 {
        let open = match i {
            0 => ease(46., 58., frame) * (1. - ease(76., 90., frame)),
            1 => ease(56., 69., frame) * (1. - ease(75., 88., frame)),
            _ => 0.,
        };
        let a = close * (1. - open);
        amount[i] = a;
        let rest = [0.03, 0.04, 0.015];
        s.angles[i + 1] = std::array::from_fn(|j| rest[j] * (1. - a) + bend[i][j] * a);
    }
    let mut h = Skeleton::new(Body::default(), &s);
    h.grasp = close;
    let lift = 4. * wrap * (1. - wrap);
    let arc = Q::from_rotation_z(-0.55 * lift) * Q::from_rotation_x(0.52 * lift);
    let thumb = &mut h.fingers[0];
    for j in 0..3 {
        thumb.rot[j] = arc * thumb.rot[j];
        thumb.joint[j + 1] = thumb.joint[0] + arc * (thumb.joint[j + 1] - thumb.joint[0]);
    }
    for (d, a) in amount.into_iter().enumerate() {
        let rot = Q::from_rotation_y(a * [-0.115, -0.036, 0.042, -0.050][d]);
        let f = &mut h.fingers[d + 1];
        for j in 0..3 {
            f.rot[j] = rot * f.rot[j];
            f.joint[j + 1] = f.joint[0] + rot * (f.joint[j + 1] - f.joint[0]);
        }
    }
    h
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

/// Support the fingertip against the palm after subdivision shrinks the
/// control surface. Only facing patches within a few mm can couple.
pub fn settle(material: &[[f32; 4]], points: &mut [[f32; 3]], seconds: f64) {
    let t = seconds * 24.;
    let grip = ease(21., 27., t) * (1. - ease(94., 100., t));
    if grip <= 0. {
        return;
    }
    let wrap = ease(28., 31., t) * (1. - ease(36., 39., t));
    // Search neighbourhoods in the palm frame, ordered index to little, then thumb.
    for (d, center) in [
        [30., 63., 28.],
        [13., 67., 14.],
        [-18., 61., 32.],
        [-28., 48., 33.],
        [8., 83., 55.],
    ]
    .into_iter()
    .enumerate()
    {
        let pressure = if d == 4 { wrap } else { grip };
        if pressure <= 0. {
            continue;
        }
        let center = crate::V::from_array(center);
        let mut moving = Vec::new();
        let mut fixed = Vec::new();
        let pos = |p: [f32; 3]| crate::V::from_array(p.map(f64::from));
        for (i, (&p, m)) in points.iter().zip(material).enumerate() {
            let v = pos(p);
            if v.distance_squared(center) > 100. {
                continue;
            }
            if (d == 4 && m[0] > 60.) || (d < 4 && m[1] > 130.) {
                moving.push((i, v));
            } else if (d == 4 && m[1] > 130.) || (d < 4 && m[1] < 94.) {
                fixed.push(v);
            }
        }
        let mut nearest = 9.;
        let mut normal = crate::V::ZERO;
        let mut site = center;
        for &(_, v) in &moving {
            for &p in &fixed {
                let delta = p - v;
                let distance = delta.length_squared();
                if distance < nearest {
                    nearest = distance;
                    normal = delta;
                    site = v;
                }
            }
        }
        let gap = nearest.sqrt();
        let shift =
            normal.normalize_or_zero() * (gap - 0.235).max(0.) * pressure * ease(3., 1.75, gap);
        for (i, v) in moving {
            points[i] =
                (v + shift * ease(8., 2., v.distance(site)) * ease(10., 7., v.distance(center)))
                    .as_vec3()
                    .to_array();
        }
    }
}
