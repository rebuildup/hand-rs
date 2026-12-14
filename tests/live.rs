use hand_motion::{live::*, Pen, DT, V};

fn default_clip() -> Performance {
    Performance::new(Pen::default(), Material::default(), 0)
}

#[test]
fn no_hidden_impulses_or_unreachable_pads() {
    let clip = default_clip();
    let angular = |w: &World| {
        let r = w.rod;
        let long = r.axis * r.omega.dot(r.axis);
        r.mass * ((1876. - w.balance.powi(2)) * (r.omega - long) + 0.5 * r.radius.powi(2) * long)
    };
    let mut partial = false;
    for frames in clip.0.windows(2) {
        let before = &frames[0].state;
        let w = &frames[1].state;
        let rig = frames[1].skeleton();
        let mut force = -9.81 * w.rod.mass * V::Z;
        let mut moment = V::ZERO;
        for (i, reaction) in w.reactions(&rig).iter().enumerate() {
            assert!(rig.fingers[i].joint[3].distance(frames[1].pads[i]) < 1e-5);
            let p = w.patches[i];
            assert!((p.hit.force + reaction.force).length() < 1e-12);
            for j in 0..3 {
                let arm = p.hit.point - rig.fingers[i].joint[j];
                assert!((reaction.moments[j] + arm.cross(p.hit.force) + p.torque).length() < 1e-10);
            }
            assert!((p.load() * 1e6 - p.hit.area * p.hit.pressure).abs() < 1e-8);
            assert!(p.shear.length() <= w.material.friction * p.load() + 1e-10);
            assert!(p.nail_force >= 0. && p.nail_force <= p.load() + 1e-10);
            partial |= p.slip_fraction > 0. && p.slip_fraction < 0.99;
            force += p.hit.force;
            moment += (p.hit.point - before.rod.center).cross(p.hit.force) + p.torque;
        }
        for h in w.supports {
            force += h.force;
            moment += (h.point - before.rod.center).cross(h.force);
        }
        let dv = w.rod.velocity - before.rod.velocity;
        assert!((w.rod.mass * dv - 1000. * DT * force).length() < 1e-10);
        assert!((angular(w) - angular(before) - 1000. * DT * moment).length() < 1e-8);
    }
    assert!(partial);
}

#[test]
fn one_turn_then_sustained_catch() {
    let clip = default_clip();
    let w = &clip.get(1536).state;
    assert!((w.angle.to_degrees() - 360.).abs() < 20.);
    assert!(w.rod.velocity.length() < 10.);
    assert!(w.rod.axis.cross(w.rod.omega).length() < 0.5);
    assert!(clip.0[1296..=1536]
        .iter()
        .all(|f| f.state.patches.iter().all(|p| p.load() > 0.)));
    assert!(clip.0[576..1104]
        .iter()
        .all(|f| f.state.patches.map(|p| p.load() > 0.) == [true, false, false]));
    let end = &clip.0.last().unwrap().state;
    assert!(end.patches.iter().all(|p| p.load() > 0.));
    assert!(end.rod.center.distance(w.rod.center) > 5.);
}

#[test]
fn prescribed_fingers_do_not_guarantee_prescribed_spin() {
    for (mass_g, friction, backing, middle_gain, delay) in [
        (12., 0.2, 1., 1., 0),
        (12., 0.52, 0., 1., 0),
        (16., 0.52, 1., 1., 0),
        (12., 0.52, 1., 0., 0),
        (12., 0.52, 1., 1., 4),
    ] {
        let clip = Performance::new(
            Pen {
                mass_g,
                middle_gain,
                ..Default::default()
            },
            Material { friction, backing },
            delay,
        );
        let w = &clip.get(1536).state;
        assert!(w.patches.iter().all(|p| p.load() == 0.));
        assert!((w.angle.to_degrees() - 360.).abs() > 20.);
        assert!(clip.0.last().unwrap().state.rod.center.z < 0.);
        if mass_g == 16. {
            assert!(clip.0.iter().any(|f| f.state.support_load() > 0.1));
        }
        for pair in clip.0.windows(2) {
            let (prev, next) = (&pair[0].state, &pair[1].state);
            let applied = next.patches.iter().map(|p| p.hit.force).sum::<V>()
                + next.supports.iter().map(|p| p.force).sum::<V>()
                - 9.81 * next.rod.mass * V::Z;
            let momentum = next.rod.mass * (next.rod.velocity - prev.rod.velocity);
            assert!((momentum - 1000. * DT * applied).length() < 1e-9);
        }
    }
}

#[test]
fn nail_orientation_friction_and_flight() {
    let mut world = World::start(Pen::default(), Material::default());
    let mut h = Hand {
        position: [V::ZERO; 3],
        nail: [V::Z; 3],
    };
    h.position[0] = world.rod.center - 14. * V::Z;
    let mut pulp = world;
    let mut smooth = world;
    smooth.material.friction = 0.;
    let v = [10. * V::X; 3];
    smooth.advance(h, v);
    assert_eq!(smooth.patches[0].shear, V::ZERO);
    world.advance(h, v);
    h.nail[0] = -V::Z;
    pulp.advance(h, v);
    assert!(world.patches[0].load() > pulp.patches[0].load());
    assert!(world.patches[0].shear.x > 0.);
    assert!(world.digits[0].offset.z < 0.);
    let before = world.rod;
    h.position = [V::ZERO; 3];
    world.advance(h, [V::ZERO; 3]);
    assert_eq!(world.patches[0].hit.force, V::ZERO);
    assert!((world.rod.velocity - before.velocity + 9810. * DT * V::Z).length() < 1e-10);
}
