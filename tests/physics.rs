use hand_motion::{motion::study, pen::*, trick::*, *};
#[test]
fn passive_wrist_and_active_extension() {
    let b = Body::default();
    let eval = |w, drive| {
        let mut s = State::default();
        s.advance(b, 2400, |_| Drive {
            wrist: w,
            curl: [drive; 5],
            ..Drive::default()
        });
        s
    };
    let passive = eval(-0.6, 0.);
    let active = eval(-0.6, -0.25);
    let flexed = eval(0.6, 0.);
    for d in 1..5 {
        assert!(passive.angles[d][0] > 0.12 && flexed.angles[d][0] < -0.12);
        assert!(active.angles[d][0] < passive.angles[d][0] - 0.1);
    }
}
#[test]
fn checkpoint() {
    let mut s = State::default();
    let b = Body::default();
    s.advance(b, 3400, study);
    let mut t = s.clone();
    s.advance(b, 8600, study);
    t.advance(b, 5300, study);
    t.advance(b, 8600, study);
    assert_eq!(t.angles, s.angles);
    assert_eq!(t.velocity, s.velocity);
}
#[test]
fn mesh_invariants() {
    let skin = Surface::default();
    let mut edges = std::collections::BTreeSet::new();
    for face in &skin.faces {
        for j in 0..4 {
            assert!(edges.insert((face[j] as usize, face[(j + 1) % 4] as usize)));
        }
    }
    for &(i, j) in &edges {
        assert!(edges.contains(&(j, i)));
    }
    let mut s = State::default();
    for tick in (0..14400).step_by(200) {
        s.advance(Body::default(), tick, study);
        let p = skin.deform(&Skeleton::new(Body::default(), &s));
        for &(i, j) in &edges {
            assert!(p[i].distance(p[j]) < 32., "edge {i} {j} tick {tick}");
        }
    }
}
#[test]
fn no_ghost_contact() {
    let mut rod = Rod::new(V::ZERO);
    let pad = Pad {
        pos: V::new(100., 0., 0.),
        radius: 8.,
        speed: V::ZERO,
    };
    let hit = rod.step(&[pad])[0];
    assert_eq!(hit.force, V::ZERO);
    assert_eq!(hit.pressure, 0.);
    assert_eq!(rod.omega, V::ZERO);
    assert!((rod.velocity.z + 9810. * DT).abs() < 1e-9);
}
#[test]
fn thumb_around_crosses_the_thumb_and_stops() {
    let mut sim = Trial::new(Pen::default());
    let mut range = (0f64, 0f64);
    let mut coast = 0;
    let mut behind = false;
    let mut lift = 0f64;
    for frame in 0..regrip::FRAMES as u64 {
        sim.seek(frame * 24);
        let r = sim.rod.center - sim.pads[0];
        range = (range.0.min(r.x), range.1.max(r.x));
        // COM must cross behind and above the thumb during single support.
        behind |= (31..56).contains(&frame) && r.y < 0. && r.z > 14. && r.x.abs() < 3.;
        lift = lift.max(sim.rod.axis.z.abs());
        let rig = sim.skeleton();
        for d in 0..3 {
            assert!(rig.fingers[d].joint[3].distance(sim.pads[d]) < 1e-5);
        }
        assert!(!sim.released);
        assert!(sim.hits[0].pressure > 0.);
        if sim.hits[1].pressure == 0. && sim.hits[2].pressure == 0. {
            coast += 1;
        }
        if frame == 27 {
            assert!(sim.hits[2].force.length() > 0.55 && sim.hits[1].force.length() == 0.);
        }
    }
    assert!(coast == 25 && behind && range.0 < -17. && range.1 > 17. && lift > 0.30);
    assert!((sim.path.last().unwrap().pose.yaw - std::f64::consts::TAU).abs() < 1e-6);
    assert!(sim.rod.velocity.length() < 1e-5 && sim.rod.omega.length() < 1e-6);
    assert!(sim.hits.iter().all(|h| h.pressure > 0.));
}
#[test]
fn perturbations_change_the_outcome() {
    for pen in [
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
        t.seek(83 * 24);
        assert!(t.released);
        assert!(t.hits.iter().all(|hit| hit.force == V::ZERO));
        assert!(t.rod.center.z < 0.);
    }
}
#[test]
fn middle_phalanx_insertion_and_deep_flexion() {
    use anatomy::Tendons;
    let s = Tendons {
        superficial: 1.,
        ..Tendons::default()
    };
    assert!(s.torque(1) > 0. && s.torque(2) == 0.);
    let d = Tendons {
        deep: 1.,
        ..Tendons::default()
    };
    assert!(d.torque(2) > 0.);
    let i = Tendons {
        intrinsic: 1.,
        ..Tendons::default()
    };
    assert!(i.torque(0) > 0. && i.torque(1) < 0. && i.torque(2) < 0.);
}
#[test]
fn metacarpal_arch_and_chain_lengths() {
    let b = Body::default();
    let mut state = State::default();
    state.advance(b, 2400, |_| Drive {
        curl: [0.25, 0.44, 0.6, 0.66, 0.79],
        opposition: 0.43,
        ..Default::default()
    });
    let rig = Skeleton::new(b, &state);
    for (d, f) in rig.fingers.iter().enumerate() {
        let base = V::from_array(anatomy::BASE[d]);
        let rest = skeleton::REST[d].map(V::from_array);
        if d == 0 {
            assert!(f.joint[0].distance(base + thumb::glide(rig.opposition)) < 1e-8);
            assert!(f.joint[0].distance(base) < 4.2);
        } else {
            assert!((base.distance(f.joint[0]) - base.distance(rest[0])).abs() < 1e-8);
        }
        for j in 0..3 {
            assert!(
                (f.joint[j + 1].distance(f.joint[j]) - rest[j + 1].distance(rest[j])).abs() < 1e-8
            );
            if j > 0 {
                let axis = anatomy::hinge(d, j);
                assert!((f.rot[j] * axis).distance(f.rot[j - 1] * axis) < 1e-8 || d == 0);
            }
        }
    }
    assert!(rig.fingers[4].joint[0].z > rig.fingers[3].joint[0].z + 6.);
}
#[test]
fn valid_body_domain() {
    assert!(Body::new(0., 1.).is_none());
    assert!(Body::new(1., f64::NAN).is_none());
    assert!(Body::new(1., 0.5).unwrap().strength() > 1.);
}
#[test]
fn force_free_interval_conserves_horizontal_momentum() {
    let p = throw::Phase {
        velocity: V::new(0.23, -0.36, 0.4),
        rate: 0.15,
        ..Default::default()
    };
    let (n, h) = p.step(Pen::default(), [[0.; 4]; 3]);
    assert_eq!(n.velocity.x, p.velocity.x);
    assert_eq!(n.velocity.y, p.velocity.y);
    assert!((n.velocity.z - p.velocity.z + 0.0981).abs() < 1e-9);
    assert!((n.rate - p.rate).abs() < 1e-10);
    assert!(h.iter().all(|f| f.force == 0.));
}

#[test]
fn wrist_sections_keep_width_depth_and_centerline_length() {
    for angle in [-1., -0.69, -0.2, 0., 0.01, 0.6, 1.] {
        for roll in [-0.92, 0., 0.91] {
            let mut state = State::default();
            state.active.wrist = angle;
            state.active.roll = roll;
            let rig = Skeleton::new(Body::default(), &state);
            let sample = |x, y, z| rig.wrist_frame(V::new(x, y, z));
            for y in [-32., -21., -6., 0., 5., 21., 32.] {
                let width = sample(30., y, 0.) - sample(-30., y, 0.);
                let depth = sample(0., y, 20.) - sample(0., y, -20.);
                let tangent = (sample(0., y + 0.001, 0.) - sample(0., y - 0.001, 0.)) / 0.002;
                assert!((width.length() - 60.).abs() < 1e-8);
                assert!((depth.length() - 40.).abs() < 1e-8);
                assert!((tangent.length() - 1.).abs() < 1e-7);
                assert!(tangent.dot(width).abs() < 0.001 && tangent.dot(depth).abs() < 0.001);
            }
        }
    }
}
#[test]
fn surface_strain_stays_bounded_in_both_shots() {
    let skin = Surface::default();
    let check = |points: Vec<V>| {
        for face in &skin.faces {
            let [a, b, c, d] = face.map(|i| i as usize);
            let rest = |i: usize| skin.rest[i].p;
            if rest(a).y.abs() > 205. {
                continue;
            }
            let original = (rest(c) - rest(a)).cross(rest(d) - rest(b)).length();
            let ratio = (points[c] - points[a])
                .cross(points[d] - points[b])
                .length()
                / original;
            assert!((0.63..1.52).contains(&ratio), "{face:?} {ratio}");
        }
    };
    let mut state = State::default();
    state.advance(Body::default(), 1400, |_| study(0.));
    state.tick = 0;
    for tick in [0, 2500, 4000, 5500, 8100, 9600, 10300, 13000] {
        state.advance(Body::default(), tick, study);
        check(skin.deform(&Skeleton::new(Body::default(), &state)));
    }
    let mut trial = Trial::new(Pen::default());
    for frame in [0, 23, 24, 28, 29, 30, 35, 44, 47, 51, 60, 83] {
        trial.seek(frame * 24);
        check(trial.vertices(&skin));
    }
}

#[test]
fn load_at_each_joint_matches_contact_wrench() {
    let mut trial = Trial::new(Pen::default());
    for frame in 0..regrip::FRAMES as u64 {
        trial.seek(frame * 24);
        let rig = trial.skeleton();
        for (d, load) in trial.reactions().iter().enumerate() {
            let hit = trial.hits[d];
            assert_eq!(load.force + hit.force, V::ZERO);
            let about_com = (hit.point - trial.rod.center).cross(hit.force);
            for (j, torque) in load.moments.iter().enumerate() {
                let transport = (rig.fingers[d].joint[j] - trial.rod.center).cross(load.force);
                assert!((*torque + transport + about_com).length() < 1e-8);
            }
        }
    }
}

#[test]
fn atlas_has_rigid_bones_and_normalized_bind_weights() {
    let atlas = atlas::Atlas::default();
    let mut bone_ids = std::collections::BTreeSet::new();
    for a in &atlas.records {
        assert!(a.iter().all(|x| x.is_finite()));
        assert!((a[7..11].iter().sum::<f32>() - 1.).abs() < 1e-5);
        if a[11] == 0. {
            bone_ids.insert(a[3] as usize);
            assert_eq!(a[7], 1.);
        }
    }
    assert_eq!(bone_ids.len(), 29);
    let mut state = State::default();
    let mut vertices = Vec::new();
    for tick in [0, 3200, 5600, 9100, 10100, 14300] {
        state.advance(Body::default(), tick, study);
        atlas.deform(&Skeleton::new(Body::default(), &state), &mut vertices);
        assert!(vertices.iter().all(|x| x.is_finite()));
        for &[i, j, _] in &atlas.faces[..atlas.bone_faces] {
            let point = |a: &[f32]| V::new(a[0] as f64, a[1] as f64, a[2] as f64);
            let delta = |index: u32| {
                let k = index as usize;
                (point(&atlas.records[k]), point(&vertices[k * 3..]))
            };
            let (a, b) = delta(i);
            let (c, d) = delta(j);
            assert!((a.distance(c) - b.distance(d)).abs() < 0.0001);
        }
    }
}

#[test]
fn regrip_transfers_load_and_feeds_the_barrel() {
    let mut trial = Trial::new(Pen::default());
    let initial = trial.barrel();
    let mut stations = Vec::new();
    let mut changing = [false; 2];
    for i in 65..regrip::FRAMES {
        trial.seek(i as u64 * 24);
        let active = trial.hits.map(|h| h.compression > 0.);
        assert!(active[0] && (active[1] || active[2]));
        for j in 0..2 {
            changing[j] |= !active[j + 1];
        }
        let s = (trial.hits[0].point - trial.barrel()).dot(trial.rod.axis);
        stations.push(s);
    }
    assert_eq!(changing, [true, true]);
    assert!(stations.windows(2).all(|a| (a[1] - a[0]).abs() < 1.25));
    assert!((stations.last().unwrap() - stations[0] - 36.4).abs() < 1e-5);
    assert!(initial.distance(trial.barrel()) < 1e-6);
}

#[test]
fn flexion_changes_actual_fold_geometry() {
    let skin = Surface::default();
    let detail = folds::FineSkin::new(&skin, 2);
    let measure = |t| {
        let points = skin.deform(&gestures::pose(t));
        let a = detail.deform(&points, 1., 1.);
        let b = detail.deform(&points, 0., 1.);
        let mut peak = 0.0f32;
        for ((p, q), r) in a.iter().zip(b.iter()).zip(&detail.material) {
            let [x, y, z, _] = *r;
            if (x - 14.).abs() < 8. && (y - 145.).abs() < 5. && z > 5. {
                peak = peak.max(glam::Vec3::from(*p).distance(glam::Vec3::from(*q)));
            }
        }
        peak
    };
    let (rest, bent) = (measure(0.), measure(0.85));
    println!("middle palmar PIP displacement mm {rest} {bent}");
    assert!(bent > rest + 0.1 && bent < 1.);
}

#[test]
fn opposition_moves_the_whole_first_ray_and_deepens_the_palm_fold() {
    let open = gestures::opposition(0.);
    let closed = gestures::opposition(2.);
    let a = open.fingers[0];
    let b = closed.fingers[0];
    assert!(a.joint[0].distance(b.joint[0]) > 3.);
    assert!(a.joint[1].distance(b.joint[1]) > 30.);
    assert!(b.rot[0].angle_between(b.rot[1]) < 0.32);
    let skin = Surface::default();
    let cage = skin.deform(&closed);
    let fine = folds::FineSkin::new(&skin, 2);
    let flat = fine.pose(&cage, 1., 1., 0.);
    let folded = fine.pose(&cage, 1., 1., closed.opposition);
    let peak = fine
        .material
        .iter()
        .zip(flat.iter().zip(folded))
        .filter(|(r, _)| {
            (r[1] - 34.).abs() < 13.
                && r[2] > 6.
                && thumb::line_distance(r[0] as f64, r[1] as f64).abs() < 2.
        })
        .map(|(_, (p, q))| glam::Vec3::from(*p).distance(glam::Vec3::from(q)))
        .fold(0_f32, f32::max);
    assert!(peak > 0.18, "fold depth change {peak}");
}

#[test]
fn final_skin_clears_the_entire_shaft_at_intermediate_ticks() {
    let mut trial = Trial::new(Pen::default());
    let skin = Surface::default();
    let fine = folds::FineSkin::new(&skin, 2);
    for tick in (22 * 24..65 * 24).step_by(12) {
        trial.seek(tick);
        let cage = trial.vertices(&skin);
        let mut pts = fine.pose(&cage, 1., 1., trial.skeleton().opposition);
        let c = trial.barrel();
        let u = trial.rod.axis;
        contact::fit(&fine.faces, &mut pts, c, u, &trial.hits);
        for face in &fine.faces {
            let v = face.map(|j| glam::Vec3::from(pts[j as usize]).as_dvec3() - c);
            let m = (v[0] + v[1] + v[2] + v[3]) / 4.;
            let delta = m - u * m.dot(u).clamp(-70., 73.);
            if delta.length_squared() > 144. {
                continue;
            }
            let n = delta.normalize();
            let bound = 5. + (73. * u.dot(n)).max(-70. * u.dot(n));
            assert!(
                v.iter().all(|p| p.dot(n) > bound),
                "tick {tick}, triangle crosses clearance plane"
            );
        }
    }
}
