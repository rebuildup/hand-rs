//! Project custom muscle commands into SVG paths, without meshing or a GPU.
use hand_motion::{
    render::{joints, Side},
    Body, Drive, Skeleton, State,
};
use std::fmt::Write;

fn main() {
    let mut state = State::default();
    let body = Body::default();
    let mut paths: [String; 5] = std::array::from_fn(|_| String::from("M"));
    for frame in 0..=120 {
        state.advance(body, frame * 40, |t| Drive {
            curl: std::array::from_fn(|d| 0.45 - 0.45 * (t * 3.4 - d as f64 * 0.65).cos()),
            opposition: 0.4 + 0.4 * (2.0 * t).sin(),
            wrist: 0.25 * (2.4 * t).sin(),
            spread: 0.3,
            ..Drive::default()
        });
        let hand = joints(&Skeleton::new(body, &state), Side::Right);
        for (path, finger) in paths.iter_mut().zip(hand) {
            let [x, y, z] = finger[3];
            write!(path, "{:.2},{:.2} ", x + 0.55 * z, 200. - y + 0.35 * z).unwrap();
        }
    }
    println!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="-80 -20 280 280" fill="none" stroke-width="1.5" stroke-linecap="round">"#
    );
    for (i, (path, color)) in paths
        .iter()
        .zip(["e56328", "df9b27", "098985", "366cc0", "6639b2"])
        .enumerate()
    {
        println!(r##"<path id="digit-{i}" stroke="#{color}" d="{path}"/>"##);
    }
    println!("</svg>");
}
