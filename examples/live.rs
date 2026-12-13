use hand_motion::{contact, folds::FineSkin, live::*, Pen, Surface, V};
use std::{
    fs::File,
    io::{BufWriter, Write},
};
fn main() -> std::io::Result<()> {
    let path = std::env::args().nth(1).expect("output stem");
    let file = |ext: &str| File::create(format!("{path}{ext}")).map(BufWriter::new);
    let mut comparison = file("-cases.csv")?;
    writeln!(comparison,"case,mass_g,balance_mm,mu,backing,middle_gain,delay_ms,yaw_640_deg,z_640_mm,speed_640_mm_s,tips_640,yaw_end_deg,z_end_mm,tips_end,thumb_impulse_Ns,index_impulse_Ns,middle_impulse_Ns,support_N_640,support_N_end")?;
    let choice = std::env::args().nth(2).unwrap_or_else(|| "standard".into());
    let mut selected = None;
    for (name, mass_g, balance_mm, friction, backing, middle_gain, delay) in [
        ("standard", 12., 4., 0.52, 1., 1., 0),
        ("slick", 12., 4., 0.2, 1., 1., 0),
        ("soft", 12., 4., 0.52, 0., 1., 0),
        ("heavy", 16., 4., 0.52, 1., 1., 0),
        ("balanced", 12., 0., 0.52, 1., 1., 0),
        ("no_flick", 12., 4., 0.52, 1., 0., 0),
        ("late", 12., 4., 0.52, 1., 1., 4),
    ] {
        let perf = Performance::new(
            Pen {
                mass_g,
                balance_mm,
                middle_gain,
            },
            Material { friction, backing },
            delay,
        );
        let a = &perf.get(64 * 24).state;
        let z = &perf.0.last().unwrap().state;
        let contacts = |w: &World| w.patches.iter().filter(|p| p.load() > 0.).count();
        write!(comparison,"{name},{mass_g},{balance_mm},{friction},{backing},{middle_gain},{},{:.3},{:.3},{:.3},{},{:.3},{:.3},{}",delay*10,a.angle.to_degrees(),a.rod.center.z,a.rod.velocity.length(),contacts(a),z.angle.to_degrees(),z.rod.center.z,contacts(z))?;
        for d in 0..3 {
            let impulse = perf.0[1..=64 * 24]
                .iter()
                .map(|f| f.state.patches[d].load() * hand_motion::DT)
                .sum::<f64>();
            write!(comparison, ",{impulse:.6}")?;
        }
        writeln!(
            comparison,
            ",{:.5},{:.5}",
            a.support_load(),
            z.support_load()
        )?;
        if choice == name {
            selected = Some(perf);
        }
    }
    if choice == "cases" {
        return Ok(());
    }
    let perf = selected.expect("unknown case");
    let skin = Surface::default();
    let fine = FineSkin::new(&skin, 2);
    let mut mesh = file(".fine")?;
    let mut bin = file(".bin")?;
    let mut top = file(".top")?;
    for f in &fine.faces {
        for v in f {
            top.write_all(&v.to_le_bytes())?;
        }
    }
    let mut rod = file(".csv")?;
    let mut trace = file("-trace.csv")?;
    let mut loads = file("-loads.csv")?;
    writeln!(
        trace,
        "s,yaw_deg,tilt_deg,cx,cy,cz,thumb_N,index_N,middle_N,speed_mm_s,axis_rate_rad_s,grip_mm,support_N"
    )?;
    writeln!(loads,"s,digit,normal_N,shear_N,nail_share_N,area_mm2,mean_kPa,peak_kPa,slip_fraction,surface_speed_mm_s,compression_mm,deflection_mm,hand_x_N,hand_y_N,hand_z_N,proximal_Nmm,intermediate_Nmm,distal_Nmm,patch_torque_Nmm")?;
    for (i, f) in perf.0.iter().enumerate() {
        let w = &f.state;
        let r = w.rod;
        let c = r.center;
        let rig = f.skeleton();
        let reactions = w.reactions(&rig);
        for (d, h) in reactions.iter().enumerate() {
            let a = w.patches[d];
            write!(loads, "{:.7},{}", f.time, ["thumb", "index", "middle"][d])?;
            for x in [
                a.load(),
                a.shear.length(),
                a.nail_force,
                a.hit.area,
                a.hit.pressure / 1000.,
                a.peak_kpa,
                a.slip_fraction,
                a.slip_speed,
                a.hit.compression,
                w.digits[d].offset.length(),
                h.force.x,
                h.force.y,
                h.force.z,
                h.moments[0].length(),
                h.moments[1].length(),
                h.moments[2].length(),
                a.torque.length(),
            ] {
                write!(loads, ",{x:.6}")?;
            }
            writeln!(loads)?;
        }
        if i % 24 != 0 {
            continue;
        }
        let [a, b, d] = w.patches.map(|x| x.load());
        writeln!(
            trace,
            "{:.2},{:.4},{:.4},{:.5},{:.5},{:.5},{a:.5},{b:.5},{d:.5},{:.4},{:.5},{:.5},{:.6}",
            f.time,
            w.angle.to_degrees(),
            r.axis.z.asin().to_degrees(),
            c.x,
            c.y,
            c.z,
            r.velocity.length(),
            r.omega.cross(r.axis).length(),
            (c - f.pads[0]).dot(r.axis),
            w.support_load()
        )?;
        let p = w.barrel();
        writeln!(
            rod,
            "{},{},{},{},{},{}",
            p.x, p.y, p.z, r.axis.x, r.axis.y, r.axis.z
        )?;
        let mut pts = f.vertices(&skin, &rig);
        for p in &mut pts {
            *p = V::from(p.as_vec3());
            for v in p.as_vec3().to_array() {
                bin.write_all(&v.to_le_bytes())?;
            }
        }
        let mut detail = fine.pose(&pts, 1., 1., rig.opposition);
        contact::fit(&fine.faces, &mut detail, w.barrel(), r.axis, &f.hits());
        for p in detail {
            for v in p {
                mesh.write_all(&v.to_le_bytes())?;
            }
        }
    }
    Ok(())
}
