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
    trial: Option<Trial>,
    pen: Pen,
    forward: Option<live::Performance>,
    dynamic: bool,
    fist: bool,
    readout: [f32; 29],
    skin: Surface,
    fine: folds::FineSkin,
    detailed: Vec<[f32; 3]>,
    data: Vec<f32>,
    pair: Vec<f32>,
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
            forward: None,
            dynamic: false,
            fist: false,
            readout: [0.; 29],
            trial: None,
            pen: Pen::default(),
            skin: Surface::default(),
            fine: folds::FineSkin::new(&Surface::default(), 2),
            detailed: Vec::new(),
            data: Vec::new(),
            pair: Vec::new(),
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
        p.trial = None;
        p.pen = Pen {
            mass_g: mass,
            balance_mm: balance,
            middle_gain: middle,
        };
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
/// Returns the last available tick or zero for invalid commands.
#[no_mangle]
pub extern "C" fn live_setup(
    mass: f64,
    balance: f64,
    gain: f64,
    friction: f64,
    backing: f64,
    delay: u32,
) -> u32 {
    if !(5.0..=32.0).contains(&mass)
        || !(-18.0..=18.0).contains(&balance)
        || !(0.0..=2.0).contains(&gain)
        || !(0.0..=1.2).contains(&friction)
        || !(0.0..=1.5).contains(&backing)
        || delay > 10
    {
        return 0;
    }
    P.with(|p| {
        let p = &mut *p.borrow_mut();
        let a = live::Performance::new(
            Pen {
                mass_g: mass,
                balance_mm: balance,
                middle_gain: gain,
            },
            live::Material { friction, backing },
            delay as usize,
        );
        let end = a.0.len() - 1;
        p.body = Body::default();
        p.forward = Some(a);
        end as u32
    })
}
#[no_mangle]
pub extern "C" fn live_readout() -> *const f32 {
    P.with(|p| p.borrow().readout.as_ptr())
}

/// Mode 5 requires live_setup first.
/// Mode 0: study at absolute tick. Mode 1: spin at absolute tick.
/// Mode 2: advance the manually driven model by the requested number of ticks.
#[no_mangle]
pub extern "C" fn frame(mode: u32, tick: u32) -> *const f32 {
    if mode > 5 || tick > 14400 {
        return std::ptr::null();
    }
    P.with(|p| {
        let p = &mut *p.borrow_mut();
        if mode == 5 && p.forward.is_none() {
            return std::ptr::null();
        }
        p.dynamic = mode == 5;
        p.fist = mode == 3;
        p.last_tick = tick;
        p.with_pen = mode == 1;
        let points = if mode == 5 {
            let f = p.forward.as_ref().unwrap().get(tick);
            f.vertices(&p.skin, &f.skeleton())
        } else if mode == 4 {
            p.skin.deform(&gestures::opposition(tick as f64 / 2400.))
        } else if mode == 3 {
            p.skin.deform(&gestures::pose(tick as f64 / 2400.))
        } else if mode == 1 {
            let t = p.trial.get_or_insert_with(|| Trial::new(p.pen));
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
        let live = p
            .forward
            .as_ref()
            .filter(|_| mode == 5)
            .map(|a| a.get(tick));
        let (barrel, rod, hits) = live.map_or_else(
            || {
                p.trial.as_ref().map_or_else(
                    || (V::ZERO, pen::Rod::new(V::ZERO), Default::default()),
                    |t| (t.barrel(), t.rod, t.hits),
                )
            },
            |f| (f.state.barrel(), f.state.rod, f.hits()),
        );
        for v in [barrel, rod.axis] {
            p.data.extend(v.as_vec3().to_array());
        }
        let rig = if mode == 5 {
            let Some(clip) = &p.forward else {
                return std::ptr::null();
            };
            clip.get(p.last_tick).skeleton()
        } else if mode == 4 {
            gestures::opposition(p.last_tick as f64 / 2400.)
        } else if mode == 3 {
            gestures::pose(p.last_tick as f64 / 2400.)
        } else if mode == 1 {
            p.trial.get_or_insert_with(|| Trial::new(p.pen)).skeleton()
        } else {
            Skeleton::new(p.body, &p.state)
        };
        p.opposition = rig.opposition;
        let lines = anatomy::segments(&rig);
        let trial = p.trial.as_ref();
        p.data.extend(rod.center.as_vec3().to_array());
        p.data
            .push(live.map_or(trial.is_some_and(|t| t.released), |f| {
                f.state.support_load() == 0. && hits.iter().all(|h| h.compression == 0.)
            }) as u8 as f32);
        for h in hits {
            p.data
                .extend([h.force.length() as f32, (h.pressure * 0.001) as f32]);
            p.data.extend(h.point.as_vec3().to_array());
        }
        p.data.push(lines.len() as f32);
        p.data.extend(lines.into_iter().flatten());
        // Live trajectories include unrestrained flight and any later impacts.
        if let Some(frame) = live {
            let trajectory = &p.forward.as_ref().unwrap().0;
            let end = (tick as usize).min(trajectory.len() - 1);
            let track = trajectory[..=end].iter().step_by(24);
            p.data.push(track.len() as f32);
            for f in track {
                p.data.extend(f.state.rod.center.as_vec3().to_array());
            }
            for (slot, patch) in p.readout[19..28]
                .as_chunks_mut::<3>()
                .0
                .iter_mut()
                .zip(frame.state.patches)
            {
                *slot = patch.hit.force.as_vec3().to_array();
            }
            p.readout[28] = frame.state.support_load() as f32;
            p.readout[0] = frame.state.angle.to_degrees() as f32;
            for (chunk, patch) in p.readout[1..19]
                .as_chunks_mut::<6>()
                .0
                .iter_mut()
                .zip(frame.state.patches)
            {
                chunk.copy_from_slice(
                    &[
                        patch.load(),
                        patch.shear.length(),
                        patch.nail_force,
                        patch.hit.pressure / 1000.,
                        patch.slip_fraction,
                        patch.hit.area,
                    ]
                    .map(|v| v as f32),
                );
            }
        } else if let Some(trial) = trial.filter(|t| mode == 1 && !t.released) {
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
        let rig = if mode == 5 {
            let Some(clip) = &p.forward else {
                return std::ptr::null();
            };
            clip.get(p.last_tick).skeleton()
        } else if mode == 4 {
            gestures::opposition(p.last_tick as f64 / 2400.)
        } else if mode == 3 {
            gestures::pose(p.last_tick as f64 / 2400.)
        } else if mode == 1 {
            p.trial.get_or_insert_with(|| Trial::new(p.pen)).skeleton()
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
        if p.fist {
            gestures::settle(
                &p.fine.material,
                &mut p.detailed,
                p.last_tick as f64 / 2400.,
            );
        }
        if p.dynamic {
            let f = p.forward.as_ref().unwrap().get(p.last_tick);
            contact::fit(
                &p.fine.faces,
                &mut p.detailed,
                f.state.barrel(),
                f.state.rod.axis,
                &f.hits(),
            );
        } else if let Some(t) = p.trial.as_ref().filter(|_| p.with_pen) {
            contact::fit(
                &p.fine.faces,
                &mut p.detailed,
                t.barrel(),
                t.rod.axis,
                &t.hits,
            );
        }
        p.detailed.as_ptr().cast()
    })
}

/// Two fine XYZ meshes, then [entered, side, digit, key, force_N, key_count],
/// key_count records [code, x, y, width, depth] in mm and entered ASCII codes.
/// A negative key index means that no finger is in a stroke window.
#[no_mangle]
pub extern "C" fn typing_frame(tick: u32, strength: f64) -> *const f32 {
    if tick > typing_ticks() || !(0.0..=1.5).contains(&strength) {
        return std::ptr::null();
    }
    P.with(|p| {
        let p = &mut *p.borrow_mut();
        let frame = typing::Pair::sample(tick as f64 / 2400., &p.skin, &p.fine, strength);
        let out = &mut p.pair;
        out.clear();
        for mesh in frame.meshes {
            out.extend(mesh.into_iter().flatten());
        }
        let pose = frame.pose;
        let [s, d, i] = pose
            .active
            .map_or([-1.; 3], |a| [a.side as f32, a.digit as f32, a.key as f32]);
        out.extend([
            pose.entered as f32,
            s,
            d,
            i,
            frame.force as f32,
            pose.keys.len() as f32,
        ]);
        for k in pose.keys {
            out.extend([
                k.code as f32,
                k.center.x as f32,
                k.center.y as f32,
                k.width as f32,
                k.depth as f32,
            ]);
        }
        out.extend(typing::TEXT.bytes().take(pose.entered).map(f32::from));
        out.as_ptr()
    })
}
#[no_mangle]
pub extern "C" fn typing_ticks() -> u32 {
    (typing::DURATION * 2400.) as u32
}

/// Stroke center for zero-based scrubbing. The sentinel is beyond the clip.
#[no_mangle]
pub extern "C" fn typing_strike(index: u32) -> u32 {
    typing::score(&typing::keyboard())
        .get(index as usize)
        .map_or(typing_ticks() + 1, |s| (s.time * 2400.).round() as u32)
}

/// Absolute-time scene. Header: [focus XYZ, span, yaw, pitch, 5 activation weights,
/// prop vertex count]. Then fine_count XYZ points, then triangle soup (XYZ, RGB24).
#[no_mangle]
pub extern "C" fn study_frame(id: u32, tick: u32, strength: f64) -> *const f32 {
    if id as usize >= studies::TITLES.len()
        || tick as f64 > studies::DURATION * 2400.
        || !(0.0..=1.5).contains(&strength)
    {
        return std::ptr::null();
    }
    P.with(|p| {
        let p = &mut *p.borrow_mut();
        let s =
            studies::Scene::sample(id as usize, tick as f64 / 2400., &p.skin, &p.fine, strength);
        s.encode(&mut p.pair);
        p.pair.as_ptr()
    })
}
