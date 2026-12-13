use hand_motion::{trick::*, *};
use std::{
    env,
    fs::File,
    io::{BufWriter, Write},
};
fn main() -> std::io::Result<()> {
    let args: Vec<_> = env::args().collect();
    let path = &args[1];
    let mut mesh = BufWriter::new(File::create(format!("{path}.bin"))?);
    let mut rod = BufWriter::new(File::create(format!("{path}.csv"))?);
    let mut trace = BufWriter::new(File::create(format!("{path}-trace.csv"))?);
    writeln!(
        trace,
        "t_sec,angle_rad,speed_rad_sec,thumb_N,index_N,middle_N,gap_tip_mm"
    )?;
    let skin = Surface::default();
    let mut trial = Trial::new(Timing::default());
    let mut a = 0.;
    let mut prev = trial.rod.axis;
    let mut err: f64 = 0.;
    for tick in 0..3360 {
        let u = trial.rod.axis;
        a += prev.cross(u).z.atan2(prev.dot(u));
        prev = u;
        let rig = trial.skeleton();
        let error = (1..3)
            .map(|d| rig.fingers[d].joint[3].distance(trial.pads[d].pos))
            .fold(0., f64::max);
        err = err.max(error);
        let [x, y, z] = trial.hits.map(|h| h.force.length());
        writeln!(
            trace,
            "{},{a},{},{x},{y},{z},{error}",
            trial.tick as f64 * DT,
            trial.rod.omega.z
        )?;
        if tick % 40 == 0 {
            let c = trial.rod.center;
            writeln!(rod, "{},{},{},{},{},{}", c.x, c.y, c.z, u.x, u.y, u.z)?;
            for v in trial.vertices(&skin) {
                for x in v.to_array() {
                    mesh.write_all(&(x as f32).to_le_bytes())?;
                }
            }
        }
        trial.step();
    }
    println!("rotation={a} rad, max IK residual={err} mm");
    Ok(())
}
