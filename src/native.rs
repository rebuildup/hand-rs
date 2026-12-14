//! Optional native C interface. See include/hand_motion.h for pointer contracts.
use crate::{
    render::{Clip, Detail, Frame, Interaction, Model, Side, Vertex},
    Body, Drive, Skeleton, State,
};
use std::{
    panic::{catch_unwind, AssertUnwindSafe},
    ptr,
};

pub struct Handle {
    model: Model,
    frame: Option<Frame>,
}
#[repr(C)]
pub struct View {
    vertices: *const Vertex,
    vertex_count: usize,
    indices: *const u32,
    index_count: usize,
    joints: *const f32,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Pose {
    angles: [[f64; 3]; 5],
    wrist: f64,
    roll: f64,
    spread: f64,
    opposition: f64,
}
fn side(value: u32) -> Option<Side> {
    match value {
        0 => Some(Side::Left),
        1 => Some(Side::Right),
        _ => None,
    }
}
#[no_mangle]
pub extern "C" fn hm_abi_version() -> u32 {
    1
}
#[no_mangle]
pub extern "C" fn hm_create(detail: u32) -> *mut Handle {
    let detail = match detail {
        1 => Detail::Preview,
        2 => Detail::Studio,
        3 => Detail::High,
        _ => return ptr::null_mut(),
    };
    catch_unwind(|| {
        Box::into_raw(Box::new(Handle {
            model: Model::new(detail),
            frame: None,
        }))
    })
    .unwrap_or(ptr::null_mut())
}
#[no_mangle]
pub unsafe extern "C" fn hm_destroy(handle: *mut Handle) {
    if !handle.is_null() {
        drop(unsafe { Box::from_raw(handle) })
    }
}
// Replace the old frame only once the new snapshot is complete.
fn update(
    handle: Option<&mut Handle>,
    wrinkles: f64,
    make: impl FnOnce(&Model) -> Option<Frame>,
) -> i32 {
    let Some(h) = handle else { return 0 };
    let result = catch_unwind(AssertUnwindSafe(|| {
        h.model.set_wrinkles(wrinkles).ok()?;
        make(&h.model)
    }));
    if let Ok(Some(frame)) = result {
        h.frame = Some(frame);
        1
    } else {
        0
    }
}
#[no_mangle]
pub unsafe extern "C" fn hm_sample(
    handle: *mut Handle,
    clip: u32,
    seconds: f64,
    wrinkles: f64,
) -> i32 {
    update(unsafe { handle.as_mut() }, wrinkles, |model| {
        model.sample(*Clip::ALL.get(clip as usize)?, seconds).ok()
    })
}
#[no_mangle]
pub unsafe extern "C" fn hm_pose(
    handle: *mut Handle,
    hand: u32,
    input: *const Pose,
    wrinkles: f64,
) -> i32 {
    let Some(p) = (unsafe { input.as_ref() }).copied() else {
        return 0;
    };
    if p.angles
        .iter()
        .flatten()
        .any(|v| !(0.0..=std::f64::consts::PI).contains(&v.abs()))
        || [p.wrist, p.roll, p.spread, p.opposition]
            .iter()
            .any(|v| !(-1.0..=1.0).contains(v))
    {
        return 0;
    }
    update(unsafe { handle.as_mut() }, wrinkles, |model| {
        let state = State {
            angles: p.angles,
            active: Drive {
                wrist: p.wrist,
                roll: p.roll,
                spread: p.spread,
                opposition: p.opposition,
                ..Drive::default()
            },
            ..State::default()
        };
        let mesh = model.pose(&Skeleton::new(Body::default(), &state), side(hand)?);
        Some(Frame {
            seconds: 0.,
            hands: vec![mesh],
            interaction: Interaction::None,
        })
    })
}
#[no_mangle]
pub unsafe extern "C" fn hm_hand(handle: *const Handle, hand: u32, out: *mut View) -> i32 {
    let Some(h) = (unsafe { handle.as_ref() })
        .and_then(|h| h.frame.as_ref())
        .and_then(|f| f.hand(side(hand)?))
    else {
        return 0;
    };
    if out.is_null() {
        return 0;
    }
    unsafe {
        out.write(View {
            vertices: h.vertices.as_ptr(),
            vertex_count: h.vertices.len(),
            indices: h.indices.as_ptr(),
            index_count: h.indices.len(),
            joints: h.joints.as_ptr().cast(),
        })
    };
    1
}
