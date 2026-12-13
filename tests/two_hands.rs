use hand_motion::{folds::FineSkin, gestures, typing::*, Surface, V};

#[test]
fn each_stroke_loads_one_cap_then_releases_it() {
    let skin = Surface::default();
    let fine = FineSkin::new(&skin, 2);
    let keys = keyboard();
    let sequence = score(&keys);
    let mut used = [[false; 5]; 2];
    let mut text = String::new();
    for (i, hit) in sequence.iter().enumerate() {
        let a = Pair::sample(hit.time, &skin, &fine, 1.);
        assert_eq!(a.pose.entered, i + 1);
        assert_eq!(a.pose.keys.iter().filter(|k| k.depth > 0.).count(), 1);
        let k = a.pose.keys[hit.key];
        assert!((1.7..=TRAVEL).contains(&k.depth));
        let spring = 0.28 + 0.12 * k.depth;
        assert!(a.force >= spring - 1e-6);
        if k.depth < TRAVEL {
            assert!((a.force - spring).abs() < 1e-6);
        }
        let gap = a.meshes[hit.side]
            .iter()
            .filter(|p| {
                (p[0] as f64 - k.center.x).abs() < k.width / 2.
                    && (p[1] as f64 - k.center.y).abs() < 8.5
            })
            .map(|p| p[2] as f64 + k.depth)
            .fold(f64::INFINITY, f64::min);
        assert!((0.0..0.04).contains(&gap));
        used[hit.side][hit.digit] = true;
        text.push(k.code as char);
        let up = Pair::sample(hit.time + 0.079, &skin, &fine, 1.);
        assert!(up.pose.keys.iter().all(|k| k.depth == 0.));
        assert_eq!(up.force, 0.);
    }
    assert_eq!(text, TEXT);
    assert_eq!(used, [[true; 5]; 2]);
}

#[test]
fn closed_fist_reaches_palm_and_crosses_thumb_over_middle_finger() {
    let skin = Surface::default();
    let fine = FineSkin::new(&skin, 2);
    let t = 32. / 24.;
    let h = gestures::pose(t);
    let mut p = fine.pose(&skin.deform(&h), 1., 1., h.opposition);
    gestures::settle(&fine.material, &mut p, t);
    // Classify subdivided facets by the parent quad's rest position and skin weights.
    let region = |digit: usize, end: f64| {
        let mut ids = Vec::new();
        for (q, sub) in skin.faces.iter().zip(fine.faces.as_chunks::<16>().0) {
            let matches = q
                .iter()
                .filter(|&&i| {
                    let v = &skin.rest[i as usize];
                    if digit == 5 {
                        v.p.y < 93. && v.p.z > 0. && v.weights.iter().all(|w| *w <= 0.6)
                    } else {
                        v.weights[digit] > 0.6 && v.p.y > end
                    }
                })
                .count();
            if matches >= 2 {
                ids.extend(sub.iter().flatten().copied());
            }
        }
        ids.sort_unstable();
        ids.dedup();
        ids.into_iter()
            .map(|i| V::from_array(p[i as usize].map(f64::from)))
            .collect::<Vec<_>>()
    };
    let close = |a: &[V], b: &[V]| a.iter().any(|u| b.iter().any(|v| u.distance(*v) < 0.4));
    let palm = region(5, 0.);
    for (d, end) in [149., 160., 151., 132.].into_iter().enumerate() {
        assert!(close(&region(d + 1, end), &palm), "finger {}", d + 1);
    }
    assert!(close(&region(0, 58.), &region(2, 110.)));
}
