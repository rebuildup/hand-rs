use hand_motion::{folds::FineSkin, skeleton::REST, studies::Scene, typing::*, Surface, V};

#[test]
fn wrist_travel_and_finger_continuity() {
    let mut prev = Stroke::at(0.);
    let mut travel = [0.; 2];
    for i in 1..=1200 {
        let next = Stroke::at(i as f64 / 240.);
        for (side, total) in travel.iter_mut().enumerate() {
            let a = &prev.hands[side];
            let b = &next.hands[side];
            *total += a.root.distance(b.root);
            for (d, f) in b.rig.fingers.iter().enumerate() {
                for j in 0..3 {
                    let len = V::from_array(REST[d][j]).distance(V::from_array(REST[d][j + 1]));
                    assert!((f.joint[j].distance(f.joint[j + 1]) - len).abs() < 1e-7);
                }
                let p = a.world(a.rig.fingers[d].joint[3]);
                assert!(p.distance(b.world(f.joint[3])) < 3.0, "finger {d} at {i}");
            }
        }
        prev = next;
    }
    assert!(travel[0] < 16.73 && travel[1] < 15.28);
}

#[test]
fn independent_and_simultaneous_contacts() {
    let skin = Surface::default();
    let fine = FineSkin::new(&skin, 2);
    for (id, t, digits, height) in [
        (1, 1.5, &[1, 2][..], 0.),
        (1, 2.7, &[1][..], 0.),
        (2, 3.26, &[1, 3, 4][..], -6.2),
        (3, 0.32, &[1][..], 0.),
        (4, 2.6, &[1, 2, 3][..], 0.),
    ] {
        let scene = Scene::sample(id, t, &skin, &fine, 1.);
        for d in 1..5 {
            let gap = scene.low(d) - height;
            if digits.contains(&d) {
                assert!(scene.contact[d] > 0.99);
                assert!((0.0..0.09).contains(&gap), "{id} {d}: {gap}");
            } else {
                assert_eq!(scene.contact[d], 0.);
                assert!(gap > 1.);
            }
        }
    }
}
