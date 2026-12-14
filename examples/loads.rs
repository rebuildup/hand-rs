use hand_motion::{trick::Trial, Pen};

fn main() {
    let mut trial = Trial::new(Pen::default());
    println!("frame,digit,x,y,z,fx,fy,fz,m0x,m0y,m0z,m1x,m1y,m1z,m2x,m2y,m2z");
    for frame in 0..hand_motion::regrip::FRAMES as u64 {
        trial.seek(frame * 24);
        for (digit, load) in trial.reactions().into_iter().enumerate() {
            print!("{frame},{digit}");
            for v in [load.point, load.force].into_iter().chain(load.moments) {
                print!(",{},{},{}", v.x, v.y, v.z);
            }
            println!();
        }
    }
}
