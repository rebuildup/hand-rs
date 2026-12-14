use super::*;
fn stroke(t: f64) -> V {
    // Three connected strokes and a lifted return for the underline.
    let a = ease(0.26, 2.93, t);
    let b = ease(2.98, 3.29, t);
    let c = ease(3.34, 3.86, t);
    let x = 65. * a + 6. * (TAU * 3. * a).sin() - 62. * b + 66. * c;
    let y = 8. * (1. - (TAU * 3. * a).cos()) + 4. * a - 9. * b + 1.8 * c;
    let lift = 5. * (1. - pulse(t, 0.24, 2.96, 0.13) - pulse(t, 3.32, 3.87, 0.12));
    V::new(x - 35., y, lift)
}
impl Scene {
    pub(super) fn write(&mut self, t: f64, skin: &Surface, fine: &FineSkin, w: f64) -> [[V; 4]; 5] {
        self.camera = [20., -11., 28., 266., -0.32, 0.67];
        self.block([0., -30., -1.1], [355., 265., 2.], 3., 0xe5dfcf);
        for i in -7..5 {
            self.block(
                [0., i as f64 * 18. - 2., -0.08],
                [350., 0.24, 0.05],
                0.,
                0x9ea9b0,
            );
        }
        self.block([-76., -30., -0.075], [0.32, 220., 0.05], 0., 0xdb9379);
        let mut prev = stroke(0.);
        for i in 1..=(t * 60.).ceil() as usize {
            let p = stroke(t.min(i as f64 / 60.));
            if p.z < 0.001 && prev.z < 0.001 {
                self.tube(prev, p, 0.48, 0.48, 0x164c78);
            }
            prev = p;
        }
        let point = stroke(t);
        let turn = Q::from_rotation_z(0.58 + 0.04 * (t * 4.).sin()) * Q::from_rotation_y(0.48);
        let offset = V::new(
            -2.0 * (t * 6.).sin(),
            point.y * 0.39 + 2.8,
            -point.z * 1.05 - 1.04 * (t * 6.).sin(),
        );
        let center = V::new(40., 106., 71.) + offset;
        let dir = V::new(-0.13, 0.64, 0.76).normalize();
        let u = V::new(0., dir.z, -dir.y).normalize();
        let v = u.cross(dir);
        let pads = [
            center + 16.85 * v - 4.0 * u,
            center + 8.6 * u + 1.9 * v - 6. * dir,
            center - 12.1 * v - 6.0 * u + 8. * dir,
        ];
        let mut h = Placed {
            rig: crate::live::rig_at(pads, 1.75),
            root: V::ZERO,
            turn,
            side: 1,
        };
        let axis = turn * V::new(dir.x, -dir.y, dir.z);
        h.root = point - h.world(center + 38. * dir);
        self.tips = h.rig.fingers.map(|f| h.world(f.joint[3]));
        self.hand = h.mesh(skin, fine, w);
        crate::contact::fit(
            &fine.faces,
            &mut self.hand,
            point + axis * 74.,
            axis,
            &Default::default(),
        );
        for p in &mut self.hand {
            p[2] = p[2].max(0.02);
        }
        for (a, b, r, s, col) in [
            (0., 3., 0.35, 1., INK),
            (3., 13., 1., 4.97, 0xbdb8ab),
            (13., 40., 4.97, 4.97, 0x283849),
            (40., 42., 4.97, 4.97, AMBER),
            (42., 130., 4.97, 4.97, 0x244762),
            (130., 134., 4.97, 4.7, 0xbcb3a0),
            (134., 142., 4.7, 4.6, INK),
        ] {
            self.tube(point + a * axis, point + b * axis, r, s, col);
        }
        self.contact = [1., 1., 1., 1., 0.];
        h.joint_positions()
    }
}
