//! Compare one-rig lower body framing with two independent foot queries.
use formwright_engine::{Character, Command, Editor, Joint, Morph};
use formwright_geometry::{foot_view_target, lower_body_view_target};
use std::{hint::black_box, time::Instant};

fn two_rigs(c: &Character) -> [f32; 3] {
    let value = |m| f32::from(c.morph(m)) / 1000.;
    let hip = 1. + 0.16 * value(Morph::HipWidth);
    let y = (0.91 + 0.08 * value(Morph::LegLength)) * (1. + 0.10 * value(Morph::Height));
    let a = [-0.086 * hip, y, -0.007];
    let b = [0.086 * hip, y, -0.007];
    let l = foot_view_target(c, true);
    let r = foot_view_target(c, false);
    std::array::from_fn(|i| (a[i] + b[i] + l[i] + r[i]) * 0.25)
}

fn main() {
    const ITERATIONS: usize = 100_000;
    let mut editor = Editor::default();
    let neutral = editor.character().clone();
    for command in [
        Command::SetMorph(Morph::Height, 800),
        Command::SetMorph(Morph::LegLength, 600),
        Command::SetMorph(Morph::HipWidth, 400),
        Command::SetJoint(Joint::LeftHipAbduction, 450),
        Command::SetJoint(Joint::LeftHipFlex, 450),
        Command::SetJoint(Joint::LeftKneeBend, 200),
    ] {
        editor.apply(command).unwrap();
    }
    println!("fixture,method,batch,iterations,elapsed_ns");
    for (label, c) in [("neutral", &neutral), ("posed", editor.character())] {
        assert_eq!(
            two_rigs(c).map(f32::to_bits),
            lower_body_view_target(c).map(f32::to_bits)
        );
        type Target = fn(&Character) -> [f32; 3];
        let methods: [(&str, Target); 2] =
            [("two-rig", two_rigs), ("one-rig", lower_body_view_target)];
        for batch in 0..5 {
            for index in [batch % 2, 1 - batch % 2] {
                let (name, run) = methods[index];
                for _ in 0..10_000 {
                    black_box(run(black_box(c)));
                }
                let start = Instant::now();
                for _ in 0..ITERATIONS {
                    black_box(run(black_box(c)));
                }
                println!(
                    "{label},{name},{batch},{ITERATIONS},{}",
                    start.elapsed().as_nanos()
                );
            }
        }
    }
}
