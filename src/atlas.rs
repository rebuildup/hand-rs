//! Retargeted BodyParts3D objects. See notices/anatomy.md for attribution.
//! These meshes share the skin rig and are not a collision solver.
use crate::{anatomy::BASE, ease, skeleton::REST, Skeleton, Q, V};

#[repr(align(4))]
pub struct Aligned<const N: usize>(pub [u8; N]);
const LEN: usize = include_bytes!("../assets/atlas.bin").len();
static STORAGE: Aligned<LEN> = Aligned(*include_bytes!("../assets/atlas.bin"));
pub static DATA: &[u8] = &STORAGE.0;

pub struct Atlas {
    pub records: Vec<[f32; 16]>,
    pub bone_faces: usize,
    pub faces: Vec<[u32; 3]>,
}

impl Default for Atlas {
    fn default() -> Self {
        let mut words = DATA
            .as_chunks::<4>()
            .0
            .iter()
            .map(|x| u32::from_le_bytes(*x));
        let [n, m, b] = std::array::from_fn(|_| words.next().unwrap() as usize);
        let records = (0..n)
            .map(|_| std::array::from_fn(|_| f32::from_bits(words.next().unwrap())))
            .collect();
        let faces = (0..m)
            .map(|_| std::array::from_fn(|_| words.next().unwrap()))
            .collect();
        assert_eq!(words.next(), None);
        Self {
            records,
            bone_faces: b,
            faces,
        }
    }
}

impl Atlas {
    /// Return xyz millimetres per vertex in atlas.csv order. The articulated
    /// phalanges and metacarpals each use one rigid transform. Muscle bellies
    /// have a small radial response to the group drive; tendon ends do not.
    pub fn deform(&self, s: &Skeleton, xyz: &mut Vec<f32>) {
        let scale = s.body.size();
        let mut transforms = [(Q::IDENTITY, V::ZERO); 32];
        for (d, finger) in s.fingers.iter().enumerate() {
            let offset = 2 + d * 4;
            let origin = V::from_array(BASE[d]);
            let rot = s.wrist * s.rays[d];
            transforms[offset] = (rot, s.wrist_frame(origin) - rot * origin);
            for j in 0..3 {
                let r = finger.rot[j];
                transforms[offset + j + 1] =
                    (r, finger.joint[j] / scale - r * V::from_array(REST[d][j]));
            }
        }
        // Two rigid forearm bones and two rows of individual carpal objects.
        // Rotate the radius around its proximal support, not through its shaft.
        let roll = Q::from_rotation_y(s.roll);
        for (j, sign) in [1., -1.].into_iter().enumerate() {
            let a = V::new(12. * sign, -230., -5.);
            let b = V::new(13. * sign, -4., -1.);
            let axis = (b - a).normalize();
            let r = Q::from_rotation_arc(roll * axis, (roll * b - a).normalize()) * roll;
            transforms[22 + j] = (r, a - r * a);
        }
        for j in 0..8 {
            let origin = V::Y * if j < 4 { 9. } else { 20. };
            let r = roll * Q::from_rotation_x(s.flexion * (0.5 + origin.y / 64.));
            transforms[24 + j] = (r, s.wrist_frame(origin) - r * origin);
        }
        xyz.clear();
        xyz.reserve(self.records.len() * 3);
        for a in &self.records {
            let mut p = V::new(a[0] as f64, a[1] as f64, a[2] as f64);
            let gain = match a[11] as i32 {
                1 | 2 => s.flexor,
                3 => s.extensor,
                4 => s.cup + s.opposition * 0.4,
                5 => s.roll.abs() * 0.25,
                _ => 0.,
            };
            let belly = V::new(a[13] as f64, a[14] as f64, a[15] as f64);
            p += belly * ((0.082 * gain).clamp(0., 0.14) * (1. - a[12] as f64));
            let mut out = V::ZERO;
            for i in 0..4 {
                let weight = a[7 + i] as f64;
                if weight == 0. {
                    break;
                }
                let id = a[3 + i] as usize;
                let q = if id == 0 {
                    if p.y < -32. {
                        Q::from_rotation_y(s.roll * ease(-247., -32., p.y)) * p
                    } else {
                        s.wrist_frame(p)
                    }
                } else {
                    let (r, t) = transforms[id];
                    r * p + t
                };
                out += q * weight;
            }
            xyz.extend((out * scale).as_vec3().to_array());
        }
    }
}
