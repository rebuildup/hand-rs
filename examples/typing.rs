use hand_motion::{folds::FineSkin, typing::*, Surface};
use std::{
    fs::File,
    io::{BufWriter, Write},
};
fn main() -> std::io::Result<()> {
    let name = std::env::args().nth(1).expect("output stem");
    let skin = Surface::default();
    let fine = FineSkin::new(&skin, 2);
    let file = |ext: &str| File::create(format!("{name}{ext}")).map(BufWriter::new);
    let mut top = file(".top")?;
    for q in &fine.faces {
        for i in q {
            top.write_all(&i.to_le_bytes())?;
        }
    }
    let mut keys = file("-keys.csv")?;
    for k in keyboard() {
        writeln!(keys, "{},{},{},{}", k.code, k.center.x, k.center.y, k.width)?;
    }
    let mut m = file(".fine")?;
    let mut trace = file("-trace.csv")?;
    writeln!(trace, "s,count,side,digit,key,depth_mm,force_N")?;
    for i in 0..=(DURATION * 40.) as usize {
        let t = i as f64 / 40.;
        let frame = Pair::sample(t, &skin, &fine, 1.);
        let a = &frame.pose;
        let (side, d, key, depth) = a.active.map_or((-1, -1, -1, 0.), |s| {
            (
                s.side as i32,
                s.digit as i32,
                s.key as i32,
                a.keys[s.key].depth,
            )
        });
        writeln!(
            trace,
            "{t},{},{side},{d},{key},{depth:.5},{:.5}",
            a.entered, frame.force
        )?;
        for x in frame.meshes {
            for p in x {
                for y in p {
                    m.write_all(&y.to_le_bytes())?;
                }
            }
        }
    }
    Ok(())
}
