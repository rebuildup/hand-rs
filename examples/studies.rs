use hand_motion::{folds::FineSkin, studies::*, Surface};
use std::{
    fs::File,
    io::{BufWriter, Write},
};
fn main() -> std::io::Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let fps = args[2].parse::<usize>().unwrap();
    let skin = Surface::default();
    let fine = FineSkin::new(&skin, 2);
    for (id, title) in TITLES.iter().enumerate() {
        if args.len() > 3 && !args[3..].iter().any(|arg| arg == title) {
            continue;
        }
        let name = format!("{}/{title}", args[1]);
        let file = |ext: &str| File::create(format!("{name}{ext}")).map(BufWriter::new);
        let mut top = file(".top")?;
        for q in &fine.faces {
            for i in q {
                top.write_all(&i.to_le_bytes())?;
            }
        }
        let mut geo = file(".fine")?;
        let mut props = file(".props")?;
        let mut log = file(".csv")?;
        writeln!(log, "t,min_z,thumb,index,middle,ring,little,h0,h1,h2,h3,h4")?;
        let mut data = Vec::new();
        for i in 0..=(DURATION * fps as f64) as usize {
            let t = i as f64 / fps as f64;
            let scene = Scene::sample(id, t, &skin, &fine, 1.);
            scene.encode(&mut data);
            let z = scene
                .hand
                .iter()
                .map(|p| p[2])
                .fold(f32::INFINITY, f32::min);
            write!(log, "{t},{z}")?;
            for x in scene.contact {
                write!(log, ",{x:.4}")?;
            }
            for j in 0..5 {
                write!(log, ",{:.4}", scene.low(j))?;
            }
            writeln!(log)?;
            for (j, x) in data.iter().enumerate() {
                if (12..12 + scene.hand.len() * 3).contains(&j) {
                    geo.write_all(&x.to_le_bytes())?;
                } else {
                    props.write_all(&x.to_le_bytes())?;
                }
            }
        }
        println!("{title} done");
    }
    Ok(())
}
