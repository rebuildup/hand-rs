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
        points
    }
}
