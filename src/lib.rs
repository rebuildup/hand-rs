//! Animation-scale reduced model. Right hand: +Y distal, +Z palmar, +X radial.
//! Public positions in mm, angles in radians, forces in N and time in seconds.
pub mod anatomy;
pub mod atlas;
pub mod motion;
pub mod pen;
pub mod skeleton;
mod strain;
pub mod surface;
mod wasm;
pub use glam::{DQuat as Q, DVec3 as V};
pub use motion::{Body, Drive, State, DT};
pub use skeleton::Skeleton;
pub use surface::Surface;
pub(crate) fn ease(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
pub mod regrip;
pub mod throw;
pub mod trick;
pub use throw::Pen;
pub mod contact;
pub mod folds;
pub mod gestures;
pub mod live;
pub mod studies;
pub mod thumb;
pub mod typing;

#[cfg(all(feature = "native", not(target_arch = "wasm32")))]
mod native;
pub mod render;
