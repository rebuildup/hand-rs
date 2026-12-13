use hand_motion::{atlas::Atlas, motion::study, *};
use std::{
    fs::File,
    io::{BufWriter, Write},
};
fn main() -> std::io::Result<()> {
    let mut out = BufWriter::new(File::create(std::env::args().nth(1).unwrap())?);
    let atlas = Atlas::default();
    let mut state = State::default();
    let mut vertices = Vec::new();
    let body = Body::default();
    state.advance(body, 1400, |_| study(0.));
    state.tick = 0;
    for frame in 0..144 {
        state.advance(body, frame * 100, study);
        atlas.deform(&Skeleton::new(body, &state), &mut vertices);
        for &x in &vertices {
            out.write_all(&x.to_le_bytes())?;
        }
    }
    Ok(())
}
