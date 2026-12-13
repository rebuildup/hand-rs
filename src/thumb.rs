//! Opposition of the first metacarpal. All dimensions are in rest-space mm.
//! The radial longitudinal fold is also the boundary of the moving thenar pad.
use crate::{ease, skeleton::REST, Q, V};
pub fn crease(y: f64) -> f64 {
    // Curves from the heel toward the first web.
    let t = (y - 29.) / 48.;
    3.0 + 3.8 * t + 24.5 * t * t
}
pub fn line_distance(x: f64, y: f64) -> f64 {
    let slope = (3.8 + 49. * (y - 29.) / 48.) / 48.;
    (x - crease(y)) / (1. + slope * slope).sqrt()
}
pub fn basal_motion(opposition: f64, adduction: f64) -> Q {
    let a = opposition;
    let shaft = V::from_array(REST[0][1]) - V::from_array(REST[0][0]);
    let swing = Q::from_axis_angle(V::new(0.61, -0.79, 0.02).normalize(), a * 0.89);
    let across = Q::from_rotation_z(0.40 * a + adduction);
    let twist = Q::from_axis_angle(shaft.normalize(), -0.34 * a);
    across * swing * twist
}
pub fn glide(amount: f64) -> V {
    V::new(-0.7, -3.9, -1.2) * amount.clamp(0., 1.)
}
pub fn attachment(p: V, original: f64) -> f64 {
    let distance = line_distance(p.x, p.y);
    let belly = ease(4., 26., p.y) * ease(83., 54., p.y) * ease(-2., 19., p.z);
    let mobile = 0.76 * belly * ease(-12., 30., distance);
    original + (1. - original) * mobile
}
pub fn raised(p: V, amount: f64) -> V {
    let t = line_distance(p.x, p.y);
    let palm = ease(5., 24., p.z) * ease(6., 24., p.y) * ease(80., 55., p.y);
    let body = (-((t - 21.) / 17.).powi(2) - ((p.y - 38.) / 28.).powi(2)).exp();
    let hollow = (-(t / 4.3).powi(2)).exp();
    palm * (V::new(-2.2 * amount, 0.45 * amount, 1.3 + 4.1 * amount) * body
        - V::Z * (0.4 + 0.76 * amount) * hollow)
}
