use super::*;
impl Scene {
    fn tri(&mut self, a: V, b: V, c: V, col: u32) {
        self.triangles
            .extend([a, b, c].map(|p| [p.x as f32, p.y as f32, p.z as f32, col as f32]));
    }
    fn quad(&mut self, a: V, b: V, c: V, d: V, col: u32) {
        self.tri(a, b, c, col);
        self.tri(c, d, a, col);
    }
    pub(super) fn block(&mut self, center: [f64; 3], size: [f64; 3], radius: f64, col: u32) {
        let o = V::from_array(center);
        let [x, y, z] = size.map(|x| x * 0.5);
        let radius = radius.min(x).min(y);
        let dz = V::Z * z;
        let mut rim = vec![];
        let n = if radius > 0. { 3 } else { 0 };
        for (i, (u, v)) in [(1., 1.), (-1., 1.), (-1., -1.), (1., -1.)]
            .into_iter()
            .enumerate()
        {
            for j in 0..=n {
                let a = (i as f64 + j as f64 / 3.) * PI * 0.5;
                rim.push(
                    o + V::new(
                        u * (x - radius) + radius * a.cos(),
                        v * (y - radius) + radius * a.sin(),
                        0.,
                    ),
                );
            }
        }
        for i in 0..rim.len() {
            let a = rim[i];
            let b = rim[(i + 1) % rim.len()];
            self.tri(o + dz, a + dz, b + dz, col);
            self.tri(o - dz, b - dz, a - dz, col);
            self.quad(a - dz, b - dz, b + dz, a + dz, col);
        }
    }
    pub(super) fn disc(&mut self, x: f64, y: f64, z: f64, r: f64, c: u32) {
        let b = V::new(x, y, z);
        self.tube(b - 0.25 * V::Z, b, r, r, c);
    }
    pub(super) fn tube(&mut self, a: V, b: V, r: f64, s: f64, c: u32) {
        let axis = (b - a).normalize_or_zero();
        if axis == V::ZERO {
            return;
        }
        let u = axis.any_orthonormal_vector();
        let v = axis.cross(u);
        let n = if r < 1. { 6 } else { 20 };
        let dir = |i| {
            let t = TAU * (i as f64) / (n as f64);
            u * t.cos() + v * t.sin()
        };
        for i in 0..n {
            let p = dir(i);
            let q = dir(i + 1);
            self.quad(a + p * r, a + q * r, b + q * s, b + p * s, c);
            self.tri(a, a + q * r, a + p * r, c);
            self.tri(b, b + p * s, b + q * s, c);
        }
    }
}
