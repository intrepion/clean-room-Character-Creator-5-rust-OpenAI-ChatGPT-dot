//! Uninstrumented deterministic workload. Timings are reports, not CI gates.
use formwright_engine::{Appearance, Character, Command, Editor, Joint, Morph};
use formwright_geometry::{character_glb, character_scene, rigged_character_glb};
use std::{hint::black_box, time::Instant};

const WARMUP: usize = 10;
const SAMPLES: usize = 120;

fn project(hand: bool) -> Character {
    let mut e = Editor::default();
    for cmd in [
        Command::SetMorph(Morph::Height, 350),
        Command::SetMorph(Morph::LegLength, -220),
        Command::SetMorph(Morph::WaistWidth, -300),
        Command::SetMorph(Morph::JawWidth, 400),
        Command::SetMorph(Morph::BodyMass, 500),
        Command::SetAppearance(Appearance::Hair, 2),
        Command::SetAppearance(Appearance::Outfit, 1),
        Command::SetJoint(Joint::LeftArmRaise, 450),
        Command::SetJoint(Joint::LeftElbowBend, 650),
        Command::SetJoint(Joint::RightHipFlex, 250),
        Command::SetJoint(Joint::RightKneeBend, 450),
        Command::SetJoint(Joint::SpineYaw, 150),
        Command::SetJoint(Joint::LeftWristFlex, 300),
        Command::SetJoint(Joint::RightAnkleFlex, 200),
    ] {
        e.apply(cmd).unwrap();
    }
    // The common fixture intentionally also builds against a pre-hand rig.
    if hand {
        for (index, value) in [(15, 650), (18, 350)] {
            e.apply(Command::SetJoint(Joint::ALL[index], value))
                .unwrap();
        }
    }
    e.character().clone()
}

fn percentiles(samples: &mut [u128]) -> (u128, u128) {
    assert!(!samples.is_empty());
    samples.sort_unstable();
    let n = samples.len();
    (samples[(n - 1) / 2], samples[(n * 95).div_ceil(100) - 1])
}

fn measure<T>(name: &str, fixture: &str, mut run: impl FnMut() -> T) {
    for _ in 0..WARMUP {
        black_box(run());
    }
    let mut samples = [0; SAMPLES];
    for elapsed in &mut samples {
        let start = Instant::now();
        let result = black_box(run());
        *elapsed = start.elapsed().as_nanos();
        // Drop after the measured operation, not in its time window.
        drop(result);
    }
    let (median, p95) = percentiles(&mut samples);
    println!("{fixture},{name},{},{median},{p95}", samples.len());
}

fn run(fixture: &str, c: &Character) {
    let scene = character_scene(c).expect("valid fixture");
    let vertices: usize = scene.parts.iter().map(|p| p.mesh.positions.len()).sum();
    let triangles: usize = scene.parts.iter().map(|p| p.mesh.indices.len() / 3).sum();
    let static_len = character_glb(c).unwrap().len();
    let rigged_len = rigged_character_glb(c).unwrap().len();
    eprintln!(
        "fixture={fixture} fingerprint={:016x} vertices={vertices} triangles={triangles} static_bytes={static_len} rigged_bytes={rigged_len}",
        c.fingerprint()
    );
    measure("scene", fixture, || character_scene(black_box(c)).unwrap());
    measure("static_glb", fixture, || {
        character_glb(black_box(c)).unwrap()
    });
    measure("rigged_glb", fixture, || {
        rigged_character_glb(black_box(c)).unwrap()
    });
}

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let hair = match args.as_slice() {
        [flag] if flag == "--short-crop" => Some(("short-crop", 0)),
        [flag] if flag == "--coiled-crop" => Some(("coiled-crop", 4)),
        [flag] if flag == "--rounded-bob" => Some(("rounded-bob", 5)),
        _ => None,
    };
    if let Some((fixture, value)) = hair {
        let mut editor = Editor::default();
        if value != 0 {
            editor
                .apply(Command::SetAppearance(Appearance::Hair, value))
                .unwrap();
        }
        println!("fixture,operation,samples,median_ns,p95_ns");
        run(fixture, editor.character());
        return;
    }
    if args.as_slice() == ["--thigh"] {
        let mut editor = Editor::new(project(false));
        println!("fixture,operation,samples,median_ns,p95_ns");
        run("common-no-thigh", editor.character());
        editor
            .apply(Command::SetMorph(Morph::ThighGirth, 1000))
            .unwrap();
        run("common-thigh", editor.character());
        return;
    }
    if args.as_slice() == ["--hip"] {
        let mut editor = Editor::new(project(false));
        println!("fixture,operation,samples,median_ns,p95_ns");
        run("common-no-hip", editor.character());
        editor
            .apply(Command::SetJoint(Joint::LeftHipAbduction, 450))
            .unwrap();
        editor
            .apply(Command::SetJoint(Joint::RightHipAbduction, 450))
            .unwrap();
        run("common-hip", editor.character());
        return;
    }
    if args.as_slice() == ["--twist"] {
        let mut editor = Editor::new(project(false));
        println!("fixture,operation,samples,median_ns,p95_ns");
        run("common-no-twist", editor.character());
        editor
            .apply(Command::SetJoint(Joint::LeftForearmTwist, 700))
            .unwrap();
        editor
            .apply(Command::SetJoint(Joint::RightForearmTwist, -700))
            .unwrap();
        run("common-twist", editor.character());
        return;
    }
    if args.as_slice() == ["--arm-girth"] {
        let mut editor = Editor::default();
        println!("fixture,operation,samples,median_ns,p95_ns");
        for (fixture, value) in [("narrow-arm", -1000), ("broad-arm", 1000)] {
            editor
                .apply(Command::SetMorph(Morph::UpperArmGirth, value))
                .unwrap();
            run(fixture, editor.character());
        }
        return;
    }
    if args.as_slice() == ["--neck"] {
        let mut editor = Editor::default();
        println!("fixture,operation,samples,median_ns,p95_ns");
        for (fixture, value) in [("narrow-neck", -1000), ("wide-neck", 1000)] {
            editor
                .apply(Command::SetMorph(Morph::NeckWidth, value))
                .unwrap();
            run(fixture, editor.character());
        }
        return;
    }
    if args.as_slice() == ["--expression"] {
        let mut editor = Editor::default();
        println!("fixture,operation,samples,median_ns,p95_ns");
        for (fixture, value) in [("neutral", 0), ("half-closed", 500)] {
            editor
                .apply(Command::SetMorph(Morph::LidClosure, value))
                .unwrap();
            let c = editor.character();
            let rigged = rigged_character_glb(c).unwrap().len();
            let expression = formwright_geometry::expression_rigged_character_glb(c)
                .unwrap()
                .len();
            eprintln!("fixture={fixture} rigged_bytes={rigged} expression_bytes={expression}");
            measure("rigged_glb", fixture, || {
                rigged_character_glb(black_box(c)).unwrap()
            });
            measure("expression_glb", fixture, || {
                formwright_geometry::expression_rigged_character_glb(black_box(c)).unwrap()
            });
        }
        return;
    }
    if args.as_slice() == ["--blink"] {
        let mut editor = Editor::default();
        println!("fixture,operation,samples,median_ns,p95_ns");
        for (fixture, value) in [("alert", -1000), ("half-closed", 500), ("closed", 1000)] {
            editor
                .apply(Command::SetMorph(Morph::LidClosure, value))
                .unwrap();
            run(fixture, editor.character());
        }
        return;
    }
    if args.as_slice() == ["--jaw"] {
        let mut editor = Editor::default();
        println!("fixture,operation,samples,median_ns,p95_ns");
        run("neutral", editor.character());
        for (fixture, value) in [("jaw-half", 500), ("jaw-open", 1000)] {
            editor
                .apply(Command::SetMorph(Morph::JawOpening, value))
                .unwrap();
            run(fixture, editor.character());
        }
        return;
    }
    if args.as_slice() == ["--colors"] {
        let mut editor = Editor::default();
        editor
            .apply(Command::SetAppearance(Appearance::TopColor, 4))
            .unwrap();
        editor
            .apply(Command::SetAppearance(Appearance::BottomColor, 2))
            .unwrap();
        println!("fixture,operation,samples,median_ns,p95_ns");
        run("neutral", &Character::default());
        run("colors", editor.character());
        return;
    }
    if args.as_slice() == ["--tank"] {
        let mut editor = Editor::default();
        editor
            .apply(Command::SetAppearance(Appearance::Outfit, 2))
            .unwrap();
        println!("fixture,operation,samples,median_ns,p95_ns");
        run("tank", editor.character());
        return;
    }
    let common_only = match args.as_slice() {
        [] => false,
        [flag] if flag == "--common" => true,
        _ => {
            eprintln!(
                "usage: benchmark_scene [--common|--tank|--colors|--jaw|--blink|--expression|--neck|--twist|--hip|--thigh|--short-crop|--coiled-crop|--rounded-bob]"
            );
            std::process::exit(2);
        }
    };
    println!("fixture,operation,samples,median_ns,p95_ns");
    run("neutral", &Character::default());
    run("common", &project(false));
    if !common_only && Joint::ALL.len() >= 19 {
        run("hands", &project(true));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn percentiles_use_sorted_lower_median_and_nearest_rank_p95() {
        assert_eq!(percentiles(&mut [8, 3, 2, 1, 9, 10, 4, 6, 5, 7]), (5, 10));
        assert_eq!(percentiles(&mut [20]), (20, 20));
    }
    #[test]
    fn fixtures_are_deterministic_and_distinct() {
        let common = project(false);
        assert_eq!(common.encode(), project(false).encode());
        assert_ne!(common.encode(), Character::default().encode());
        if Joint::ALL.len() >= 19 {
            assert_ne!(project(true).encode(), common.encode());
            assert_eq!(project(true).encode(), project(true).encode());
        }
    }
}
