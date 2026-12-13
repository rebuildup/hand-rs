use crate::{Skeleton, V};
#[derive(Clone, Debug)]
pub struct Vertex {
    pub p: V,
    pub weights: [f64; 5],
    pub nail: f32,
    pub blush: f32,
}
pub struct Surface {
    patches: Vec<crate::strain::Patch>,
    pub rest: Vec<Vertex>,
    pub faces: Vec<[u32; 4]>,
}
impl Default for Surface {
    fn default() -> Self {
        let data = include_bytes!("../assets/right.bin");
        let mut words = data
            .as_chunks::<4>()
            .0
            .iter()
            .map(|b| u32::from_le_bytes(*b));
        let n = words.next().unwrap();
        let k = words.next().unwrap();
        let rest: Vec<Vertex> = (0..n)
            .map(|_| {
                let mut f = || f32::from_bits(words.next().unwrap());
                Vertex {
                    p: V::new(f() as f64, f() as f64, f() as f64),
                    weights: std::array::from_fn(|_| f() as f64),
                    nail: f(),
                    blush: f(),
                }
            })
            .collect();
        let faces: Vec<[u32; 4]> = (0..k)
            .map(|_| std::array::from_fn(|_| words.next().unwrap()))
            .collect();
        assert_eq!(words.next(), None);
        let patches = crate::strain::patches(&rest, &faces);
        Self {
            rest,
            faces,
            patches,
        }
    }
}
impl Surface {
    pub fn deform(&self, s: &Skeleton) -> Vec<V> {
        let mut points: Vec<V> = self
            .rest
            .iter()
            .map(|v| s.map(crate::anatomy::contour(v), &v.weights))
            .collect();
        crate::strain::relax(&self.patches, &mut points, &self.rest, s);
        crate::anatomy::landmarks(s, &self.rest, &mut points);
        crate::strain::limit(&self.faces, &self.rest, &mut points, s.body.size());
        if s.grasp > 0. {
            // Redistribute compressed tissue around the palmar webs.
            let mut sum = vec![(V::ZERO, 0.); points.len()];
            for _ in 0..6 {
                sum.fill((V::ZERO, 0.));
                for q in &self.faces {
                    for j in 0..4 {
                        let a = q[j] as usize;
                        sum[a].0 +=
                            points[q[(j + 1) % 4] as usize] + points[q[(j + 3) % 4] as usize];
                        sum[a].1 += 2.;
                    }
                }
                for ((v, p), (acc, n)) in self.rest.iter().zip(&mut points).zip(&sum) {
                    let gain = crate::ease(27., 9., (v.p.y - 112.).abs())
                        * crate::ease(47., 34., v.p.x.abs())
                        * s.grasp;
                    *p = p.lerp(*acc / *n, 0.62 * gain);
                }
            }
        }
        points
    }
}
