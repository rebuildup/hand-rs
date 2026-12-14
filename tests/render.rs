use hand_motion::{render::*, Body, Skeleton, State, V};
use std::{
    mem::{offset_of, size_of},
    sync::Arc,
};

#[test]
fn layout_and_custom_pose() {
    assert_eq!(
        (
            size_of::<Vertex>(),
            offset_of!(Vertex, normal),
            offset_of!(Vertex, rest_palm)
        ),
        (40, 12, 24)
    );
    let mut s = State::default();
    s.angles[3] = [0.4, 0.9, 0.47];
    let rig = Skeleton::new(Body::new(1.1, 0.2).unwrap(), &s);
    let model = Model::new(Detail::Preview);
    let a = model.pose(&rig, Side::Left);
    let b = model.pose(&rig, Side::Right);
    assert_eq!(a.vertex_bytes().len(), a.vertices.len() * 40);
    assert_eq!(
        &a.vertex_bytes()[..4],
        &a.vertices[0].position[0].to_ne_bytes()
    );
    assert_eq!(&a.index_bytes()[4..8], &a.indices[1].to_ne_bytes());
    assert_eq!(a.joints, joints(&rig, Side::Left));
    assert_eq!(a.joints[3][3][0], -b.joints[3][3][0]);
    for (l, r) in a.vertices.iter().zip(b.vertices) {
        assert_eq!(l.rest_palm, r.rest_palm);
        assert_eq!(l.position, [-r.position[0], r.position[1], r.position[2]]);
        assert!((l.normal[0] + r.normal[0]).abs() < 1e-5);
    }
}
#[test]
fn clip_contract() {
    let mut model = Model::new(Detail::Preview);
    for t in [f64::NAN, -1., 6.001, f64::INFINITY] {
        assert!(matches!(model.sample(Clip::Study, t), Err(Error::Time)));
        assert_eq!(model.set_wrinkles(t), Err(Error::Wrinkles));
    }
    for (i, clip) in Clip::ALL.into_iter().enumerate() {
        assert_eq!(clip as usize, i);
        let f = model.sample(clip, clip.duration()).unwrap();
        assert!((f.seconds - clip.duration()).abs() < 1e-7);
        assert_eq!(f.hands.len(), if clip == Clip::Typing { 2 } else { 1 });
        for hand in f.hands {
            assert_eq!(hand.vertices.len(), model.vertex_count());
            assert!(hand
                .joints
                .iter()
                .flatten()
                .flatten()
                .all(|x| x.is_finite()));
            for v in &hand.vertices {
                assert!(v.position.iter().all(|x| x.is_finite()));
                assert!((glam::Vec3::from(v.normal).length() - 1.).abs() < 1e-5);
                assert!((0.0..=1.0).contains(&v.rest_palm[3]));
            }
            let volume: f64 = hand
                .indices
                .as_chunks::<3>()
                .0
                .iter()
                .map(|tri| {
                    let [a, b, c] =
                        tri.map(|j| V::from(hand.vertices[j as usize].position.map(f64::from)));
                    a.dot(b.cross(c)) / 6.
                })
                .sum();
            assert!(volume > 0., "{clip:?} {:?} {volume}", hand.side);
        }
    }
}
#[test]
fn seek_and_reuse() {
    let m = Model::default();
    let a = m.sample(Clip::Typing, 0.57).unwrap();
    let b = m.sample(Clip::Wave, 1.2).unwrap();
    let c = m.sample(Clip::Typing, 0.57).unwrap();
    assert!(matches!(a.interaction, Interaction::Keyboard { .. }));
    assert!(Arc::ptr_eq(&a.hands[1].indices, &b.hands[0].indices));
    assert!(!Arc::ptr_eq(&a.hands[0].indices, &a.hands[1].indices));
    for (x, y) in a.hands.iter().zip(c.hands) {
        assert_eq!(x.joints, y.joints);
        assert!(x
            .vertices
            .iter()
            .zip(y.vertices)
            .all(|(v, w)| v.position == w.position));
    }
}

#[test]
fn interaction_data_match_each_clip() {
    let m = Model::default();
    let Interaction::Keyboard {
        keys,
        active: Some(hit),
        force_n,
        ..
    } = m.sample(Clip::Typing, 0.36).unwrap().interaction
    else {
        panic!()
    };
    assert!(keys[hit.key].depth > 0. && force_n > 0.);
    let Interaction::Pen(p) = m.sample(Clip::ThumbAround, 0.64).unwrap().interaction else {
        panic!()
    };
    assert!(p.patches.iter().all(|patch| patch.load() > 0.));
    let Interaction::Study {
        triangles,
        activation,
    } = m.sample(Clip::Writing, 1.).unwrap().interaction
    else {
        panic!()
    };
    assert!(!triangles.is_empty() && triangles.len() % 3 == 0);
    assert_eq!(activation, [1., 1., 1., 1., 0.]);
}
