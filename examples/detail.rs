use hand_motion::{folds::FineSkin, Surface, V};
use std::{
    env,
    fs::File,
    io::{BufWriter, Read, Write},
};
fn main() -> std::io::Result<()> {
    let args: Vec<_> = env::args().collect();
    let skin = Surface::default();
    let detail = FineSkin::new(&skin, args.get(2).map_or(2, |s| s.parse().unwrap()));
    let path = &args[1];
    let mut mesh = BufWriter::new(File::create(format!("{path}.fine"))?);
    let mut topo = BufWriter::new(File::create(format!("{path}.top"))?);
    for f in &detail.faces {
        for i in f {
            topo.write_all(&i.to_le_bytes())?;
        }
    }
    let mut data = Vec::new();
    File::open(format!("{path}.bin"))?.read_to_end(&mut data)?;
    let cage: Vec<_> = data
        .as_chunks::<12>()
        .0
        .iter()
        .map(|s| {
            V::from_array(std::array::from_fn(|i| {
                f32::from_le_bytes(s[4 * i..4 * i + 4].try_into().unwrap()) as f64
            }))
        })
        .collect();
    assert!(cage.len().is_multiple_of(skin.rest.len()));
    for frame in cage.chunks_exact(skin.rest.len()) {
        for p in detail.deform(frame, 1., 1.) {
            for k in p {
                mesh.write_all(&k.to_le_bytes())?;
            }
        }
    }
    Ok(())
}
