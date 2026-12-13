use hand_motion::*;
use std::{
    env,
    fs::File,
    io::{BufWriter, Write},
};
fn main() -> std::io::Result<()> {
    let mut mesh = BufWriter::new(File::create(format!(
        "{}.bin",
        env::args().nth(1).unwrap()
    ))?);
    let skin = Surface::default();
    for i in 0..121 {
        let t = i as f64;
        let rig = if env::args().nth(2).is_some() {
            gestures::opposition(t / 24.)
        } else {
            gestures::pose(t / 24.)
        };
        for v in skin.deform(&rig) {
            for x in v.to_array() {
                mesh.write_all(&(x as f32).to_le_bytes())?;
            }
        }
    }
    Ok(())
}
