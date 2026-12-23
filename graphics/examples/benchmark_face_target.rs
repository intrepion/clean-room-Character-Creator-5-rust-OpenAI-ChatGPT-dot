//! Isolated release-build CPU cost of the shared framing calculation.
use formwright_engine::{Command, Editor, Joint, Morph};
use formwright_geometry::face_view_target;
use std::{hint::black_box, time::Instant};

fn main() {
    const ITERATIONS: usize = 100_000;
    let mut editor = Editor::default();
    let neutral = editor.character().clone();
    editor.apply(Command::SetMorph(Morph::Height, 500)).unwrap();
    editor
        .apply(Command::SetMorph(Morph::LegLength, -400))
        .unwrap();
    editor
        .apply(Command::SetJoint(Joint::SpineBend, 300))
        .unwrap();
    editor
        .apply(Command::SetJoint(Joint::HeadYaw, 200))
        .unwrap();
    let posed = editor.character().clone();
    println!("fixture,batch,iterations,elapsed_ns");
    for (label, c) in [("neutral", neutral), ("posed", posed)] {
        for _ in 0..10_000 {
            black_box(face_view_target(black_box(&c)));
        }
        for batch in 0..5 {
            let start = Instant::now();
            for _ in 0..ITERATIONS {
                black_box(face_view_target(black_box(&c)));
            }
            println!(
                "{label},{batch},{ITERATIONS},{}",
                start.elapsed().as_nanos()
            );
        }
    }
}
