use hand_motion::{trick::*, *};
use std::{
    env,
    fs::File,
    io::{BufWriter, Write},
};
fn main() -> std::io::Result<()> {
    let path = &env::args().nth(1).unwrap();
    let mut mesh = BufWriter::new(File::create(format!("{path}.bin"))?);
    let mut rod = BufWriter::new(File::create(format!("{path}.csv"))?);
    let mut trace = BufWriter::new(File::create(format!("{path}-trace.csv"))?);
    let mut bones = BufWriter::new(File::create(format!("{path}-bones.csv"))?);
    writeln!(trace,"t_sec,angle_rad,tilt_rad,cx,cy,cz,thumb_N,index_N,middle_N,thumb_kPa,index_kPa,middle_kPa,max_ik_error_mm")?;
    let skin = Surface::default();
    let mut sim = Trial::new(Pen::default());
    let mut worst = 0.0f64;
    for i in 0..regrip::FRAMES as u64 {
        sim.seek(i * 24);
        let s = sim.skeleton();
        let sample = &sim.path[(i as usize).saturating_sub(22).min(throw::N)];
        let com = sim.rod.center;
        let [x, y, z] = sim.hits.map(|h| h.force.length());
        let [a, b, d] = sim.hits.map(|h| h.pressure * 0.001);
        let err = (0..3)
            .map(|j| s.fingers[j].joint[3].distance(sim.pads[j]))
            .fold(0., f64::max);
        worst = worst.max(err);
        writeln!(
            trace,
            "{},{},{},{},{},{},{x},{y},{z},{a},{b},{d},{err}",
            i as f64 / 100.,
            sample.pose.yaw,
            sample.pose.pitch,
            com.x,
            com.y,
            com.z
        )?;
        let c = sim.barrel();
        let u = sim.rod.axis;
        writeln!(rod, "{},{},{},{},{},{}", c.x, c.y, c.z, u.x, u.y, u.z)?;
        for f in s.fingers {
            for pt in f.joint {
                writeln!(bones, "{},{},{}", pt.x, pt.y, pt.z)?;
            }
        }
        for v in sim.vertices(&skin) {
            for x in v.to_array() {
                mesh.write_all(&(x as f32).to_le_bytes())?;
            }
        }
    }
    println!("yaw {} worst {worst}", sim.path.last().unwrap().pose.yaw);
    Ok(())
}
