//! One independent simulation per WebAssembly instance. Returned pointers borrow
//! linear memory until the next export call. No host allocation is required.
#![cfg(target_arch = "wasm32")]
use crate::{
    trick::{Timing, Trial},
    *,
};
use std::cell::RefCell;
struct Player {
    body: Body,
    state: State,
    trial: Trial,
    skin: Surface,
    data: Vec<f32>,
    input: Drive,
}
fn settled() -> State {
    let mut s = State::default();
    for _ in 0..1400 {
        s.step(Body::default(), motion::study(0.), [[0.; 3]; 5]);
    }
    s.tick = 0;
    s
}
impl Default for Player {
    fn default() -> Self {
        Self {
            body: Body::default(),
            state: settled(),
            trial: Trial::new(Timing::default()),
            skin: Surface::default(),
            data: Vec::new(),
            input: Drive::default(),
        }
    }
}
thread_local! {static P:RefCell<Player>=RefCell::new(Player::default());}
#[no_mangle]
pub extern "C" fn count() -> usize {
    P.with(|p| p.borrow().skin.rest.len())
}
#[no_mangle]
pub extern "C" fn quads() -> usize {
    P.with(|p| p.borrow().skin.faces.len())
}
#[no_mangle]
pub extern "C" fn faces() -> *const u32 {
    P.with(|p| p.borrow().skin.faces.as_ptr().cast())
}
#[no_mangle]
pub extern "C" fn reset(size: f64, build: f64, stroke: f64, close: f64) -> i32 {
    let Some(body) = Body::new(size, build) else {
        return 0;
    };
    if !(0.025..=0.085).contains(&stroke) || !(0.40..=0.85).contains(&close) {
        return 0;
    }
    P.with(|p| {
        let p = &mut *p.borrow_mut();
        p.body = body;
        p.state = settled();
        p.input = Drive::default();
        p.trial = Trial::new(Timing {
            stroke,
            close,
            ..Timing::default()
        });
    });
    1
}
#[no_mangle]
pub extern "C" fn control(channel: usize, value: f64) -> i32 {
    if !value.is_finite() || value.abs() > 1. {
        return 0;
    }
    P.with(|p| {
        let a = &mut p.borrow_mut().input;
        match channel {
            0 => a.wrist = value,
            1 => a.roll = value,
            2 => a.spread = value,
            3 => a.opposition = value,
            4 => a.effort = value,
            5..=9 => a.curl[channel - 5] = value,
            10..=24 => a.fine[(channel - 10) / 3][(channel - 10) % 3] = value,
            _ => return 0,
        }
        1
    })
}
/// Mode 0: study at absolute tick. Mode 1: spin at absolute tick.
/// Mode 2: advance the manually driven model by the requested number of ticks.
#[no_mangle]
pub extern "C" fn frame(mode: u32, tick: u32) -> *const f32 {
    if mode > 2 || tick > 14400 {
        return std::ptr::null();
    }
    P.with(|p| {
        let p = &mut *p.borrow_mut();
        let points = if mode == 1 {
            let t = &mut p.trial;
            if t.tick > tick as u64 {
                *t = Trial::new(t.timing)
            }
            while t.tick < (tick as u64) {
                t.step();
            }
            t.vertices(&p.skin)
        } else {
            if mode == 0 {
                if p.state.tick > tick as u64 {
                    p.state = settled();
                }
                p.state.advance(p.body, tick as u64, motion::study);
            } else {
                p.state
                    .advance(p.body, p.state.tick + tick as u64, |_| p.input);
            }
            p.skin.deform(&Skeleton::new(p.body, &p.state))
        };
        p.data.clear();
        for v in points {
            p.data.extend(v.as_vec3().to_array());
        }
        for v in [p.trial.rod.center, p.trial.rod.axis] {
            p.data.extend(v.as_vec3().to_array());
        }
        p.data.as_ptr()
    })
}
