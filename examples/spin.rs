use hand_motion::{trick::*, *};
fn main() {
    let args: Vec<f64> = std::env::args()
        .skip(1)
        .map(|a| a.parse().unwrap())
        .collect();
    let mut t = Timing::default();
    if args.len() >= 4 {
        t = Timing {
            stroke: args[0],
            close: args[1],
            offset: args[2],
            grip: args[3],
        }
    }
    let mut sim = Trial::new(t);
    let mut angle = 0.;
    let mut prev = sim.rod.axis;
    println!("center {:?}", sim.center);
    for i in 1..=3360 {
        sim.step();
        let a = sim.rod.axis;
        angle += prev.cross(a).z.atan2(prev.dot(a));
        prev = a;
        if i % 96 == 0 || ((480..540).contains(&i) && i % 6 == 0) {
            println!(
                "{:.4} {:.2} {:.2} {:?} {:?}",
                i as f64 * DT,
                angle,
                sim.rod.omega.z,
                (sim.rod.center - sim.center)
                    .to_array()
                    .map(|x| (x * 100.).round() / 100.),
                sim.hits.map(|h| (h.compression * 1000.).round() as i32)
            );
        }
    }
}
