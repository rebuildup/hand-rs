//! One independent simulation per WebAssembly instance. Returned pointers borrow
//! linear memory until the next export call. No host allocation is required.
#![cfg(target_arch = "wasm32")]
use crate::{trick::Trial, *};
use std::cell::RefCell;
struct Player {
    atlas: crate::atlas::Atlas,
    inside: Vec<f32>,
    body: Body,
    state: State,
    trial: Trial,
    skin: Surface,
    fine: folds::FineSkin,
    detailed: Vec<[f32; 3]>,
    data: Vec<f32>,
    input: Drive,
    last_tick: u32,
    with_pen: bool,
    opposition: f64,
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
            atlas: crate::atlas::Atlas::default(),
            inside: Vec::new(),
            state: settled(),
            trial: Trial::new(Pen::default()),
            skin: Surface::default(),
            fine: folds::FineSkin::new(&Surface::default(), 2),
            detailed: Vec::new(),
            data: Vec::new(),
            input: Drive::default(),
            last_tick: 0,
            with_pen: false,
            opposition: 0.,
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
pub extern "C" fn reset(size: f64, build: f64, mass: f64, balance: f64, middle: f64) -> i32 {
    let Some(body) = Body::new(size, build) else {
        return 0;
    };
    if !(5.0..=32.0).contains(&mass)
        || !(-18.0..=18.0).contains(&balance)
        || !(0.0..=2.0).contains(&middle)
    {
        return 0;
    }
    P.with(|p| {
        let p = &mut *p.borrow_mut();
        p.body = body;
        p.state = settled();
        p.input = Drive::default();
        p.trial = Trial::new(Pen {
            mass_g: mass,
            balance_mm: balance,
            middle_gain: middle,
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
    if mode > 4 || tick > 14400 {
        return std::ptr::null();
    }
    P.with(|p| {
        let p = &mut *p.borrow_mut();
        p.last_tick = tick;
        p.with_pen = mode == 1;
        let points = if mode == 4 {
            p.skin.deform(&gestures::opposition(tick as f64 / 2400.))
        } else if mode == 3 {
            p.skin.deform(&gestures::pose(tick as f64 / 2400.))
        } else if mode == 1 {
            let t = &mut p.trial;
            t.seek(tick as u64);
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
        for v in [p.trial.barrel(), p.trial.rod.axis] {
            p.data.extend(v.as_vec3().to_array());
        }
        let rig = if mode == 4 {
            gestures::opposition(p.last_tick as f64 / 2400.)
        } else if mode == 3 {
            gestures::pose(p.last_tick as f64 / 2400.)
        } else if mode == 1 {
            p.trial.skeleton()
        } else {
            Skeleton::new(p.body, &p.state)
        };
        p.opposition = rig.opposition;
        let lines = anatomy::segments(&rig);
        let trial = &p.trial;
        p.data.extend(trial.rod.center.as_vec3().to_array());
        p.data.push(trial.released as u8 as f32);
        for h in trial.hits {
            p.data
                .extend([h.force.length() as f32, (h.pressure * 0.001) as f32]);
            p.data.extend(h.point.as_vec3().to_array());
        }
        p.data.push(lines.len() as f32);
        p.data.extend(lines.into_iter().flatten());
        // Draw the past centre-of-mass track only while the grip is valid.
        if mode == 1 && !trial.released {
            let n = (tick as usize / throw::TICKS)
                .saturating_sub(throw::START)
                .min(throw::N);
            p.data.push((n + 2) as f32);
            for sample in &trial.path[..=n] {
                p.data
                    .extend(sample.pose.rod(trial.pen).center.as_vec3().to_array());
            }
            p.data.extend(trial.rod.center.as_vec3().to_array());
        } else {
            p.data.push(0.);
        }
        p.data.as_ptr()
    })
}

#[no_mangle]
pub extern "C" fn atlas_data() -> *const u8 {
    crate::atlas::DATA.as_ptr()
}

#[no_mangle]
pub extern "C" fn atlas_frame(mode: u32) -> *const f32 {
    P.with(|slot| {
        let p = &mut *slot.borrow_mut();
        let rig = if mode == 4 {
            gestures::opposition(p.last_tick as f64 / 2400.)
        } else if mode == 3 {
            gestures::pose(p.last_tick as f64 / 2400.)
        } else if mode == 1 {
            p.trial.skeleton()
        } else {
            Skeleton::new(p.body, &p.state)
        };
        p.atlas.deform(&rig, &mut p.inside);
        p.inside.as_ptr()
    })
}

#[no_mangle]
pub extern "C" fn fine_count() -> usize {
    P.with(|p| p.borrow().fine.material.len())
}
#[no_mangle]
pub extern "C" fn fine_faces() -> *const u32 {
    P.with(|p| p.borrow().fine.faces.as_ptr().cast())
}
#[no_mangle]
pub extern "C" fn fine_material() -> *const f32 {
    P.with(|p| p.borrow().fine.material.as_ptr().cast())
}
#[no_mangle]
pub extern "C" fn fine_frame(strength: f64) -> *const f32 {
    P.with(|p| {
        let p = &mut *p.borrow_mut();
        if p.data.len() < p.skin.rest.len() * 3 || !(0.0..=1.5).contains(&strength) {
            return std::ptr::null();
        }
        let cage: Vec<_> = p.data[..p.skin.rest.len() * 3]
            .as_chunks::<3>()
            .0
            .iter()
            .map(|a| V::new(a[0] as f64, a[1] as f64, a[2] as f64))
            .collect();
        p.detailed = p.fine.pose(&cage, strength, p.body.size(), p.opposition);
        if p.with_pen {
            contact::fit(
                &p.fine.faces,
                &mut p.detailed,
                p.trial.barrel(),
                p.trial.rod.axis,
                &p.trial.hits,
            );
        }
        p.detailed.as_ptr().cast()
    })
}
