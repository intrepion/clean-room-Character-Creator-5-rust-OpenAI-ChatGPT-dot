//! Isolated uninstrumented CPU cost of off-axis hand framing.
use formwright_engine::{Command, Editor, Joint, Morph};
use formwright_geometry::hand_view_target;
use std::{hint::black_box, time::Instant};

fn main() {
    const ITERATIONS: usize = 100_000;
    let mut editor = Editor::default();
    let neutral = editor.character().clone();
    for command in [
        Command::SetMorph(Morph::Height, 500),
        Command::SetMorph(Morph::ArmLength, 1000),
        Command::SetJoint(Joint::SpineBend, 300),
        Command::SetJoint(Joint::LeftArmRaise, 300),
        Command::SetJoint(Joint::LeftElbowBend, 650),
        Command::SetJoint(Joint::LeftWristFlex, 300),
    ] {
        editor.apply(command).unwrap();
    }
    println!("fixture,batch,iterations,elapsed_ns");
    for (label, c) in [("neutral", &neutral), ("posed", editor.character())] {
        for _ in 0..10_000 {
            black_box(hand_view_target(black_box(c), true));
        }
        for batch in 0..5 {
            let start = Instant::now();
            for _ in 0..ITERATIONS {
                black_box(hand_view_target(black_box(c), true));
            }
            println!(
                "{label},{batch},{ITERATIONS},{}",
                start.elapsed().as_nanos()
            );
        }
    }
}
