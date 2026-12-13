use hand_motion::{motion::study, *};
use std::{
    env,
    fs::File,
    io::{BufWriter, Write},
};
fn main() -> std::io::Result<()> {
    let args: Vec<_> = env::args().collect();
    let fps: usize = args.get(2).map_or(24, |x| x.parse().unwrap());
    let mut o = BufWriter::new(File::create(&args[1])?);
    let mut state = State::default();
    let skin = Surface::default();
    let body = Body::default();
    for _ in 0..1400 {
        state.step(body, study(0.), [[0.; 3]; 5]);
    }
    state.tick = 0;
    for frame in 0..fps * 6 {
        state.advance(body, ((frame * 2400) / fps) as u64, study);
        let s = Skeleton::new(body, &state);
        if frame % fps == 0 {
            eprintln!(
                "{} {:?} pads {:?}",
                frame,
                state.angles[1],
                s.fingers.map(|f| f.joint[3].to_array().map(|x| x as i32))
            );
        }
        for v in skin.deform(&s) {
            for a in v.to_array() {
                o.write_all(&(a as f32).to_le_bytes())?;
            }
        }
    }
    o.flush()
}
