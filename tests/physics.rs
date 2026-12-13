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
fn turn(close: f64) -> (f64, usize) {
    let mut sim = Trial::new(Timing {
        close,
        ..Timing::default()
    });
    let mut a = 0.;
    let mut held = 0;
    for _ in 0..3360 {
        let prev = sim.rod.axis;
        sim.step();
        let current = sim.rod.axis;
        a += prev.cross(current).z.atan2(prev.dot(current));
        let rig = sim.skeleton();
        for d in 1..3 {
            assert!(rig.fingers[d].joint[3].distance(sim.pads[d].pos) < 1e-5);
        }
        if sim.hits.iter().all(|h| h.pressure > 0.) && sim.rod.omega.length() < 0.5 {
            held += 1;
        } else {
            held = 0;
        }
    }
    (a, held)
}
#[test]
fn recovery_and_early_close() {
    let (a, held) = turn(0.560);
    println!("rotation {a} rad, settled contact {} s", held as f64 * DT);
    assert!((a - std::f64::consts::TAU).abs() < 0.01 && held >= 1200);
    let (early, _) = turn(0.500);
    assert!((early - std::f64::consts::PI).abs() < 0.02);
}
#[test]
fn valid_body_domain() {
    assert!(Body::new(0., 1.).is_none());
    assert!(Body::new(1., f64::NAN).is_none());
    assert!(Body::new(1., 0.5).unwrap().strength() > 1.);
}
#[test]
fn refine_contact_step() {
    let mut a = Trial::new(Timing::default());
    let mut b = Trial::new(Timing::default());
    let mut worst = 0f64;
    for _ in 0..3360 {
        a.step();
        b.step_with_substeps(32);
        worst = worst.max(a.rod.axis.distance(b.rod.axis));
    }
    println!("max axis difference 16 vs 32 substeps: {worst}");
    assert!(worst < 0.05);
    assert!(b.rod.axis.distance(V::Y) < 0.01);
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
    let mut trial = Trial::new(Timing::default());
    for frame in [0, 12, 14, 15, 16, 17, 18, 19, 25, 35, 60, 83] {
        while trial.tick < frame * 40 {
            trial.step()
        }
        check(trial.vertices(&skin));
    }
}
