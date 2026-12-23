//! Read a host camera packet and compare it with raw wgpu's production
//! inspection calculation for the same character. No GPU is required.
use formwright_engine::Character;
use formwright_render::{Camera, Inspection};

fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    assert_eq!(
        args.len(),
        3,
        "compare_mobile_camera PROJECT|neutral left|right|left-foot|right-foot CAMERA"
    );
    let character = if args[0] == "neutral" {
        Character::default()
    } else {
        Character::decode(&std::fs::read(&args[0]).unwrap()).unwrap()
    };
    let view = match args[1].to_str() {
        Some("left") => Inspection::LeftHand,
        Some("right") => Inspection::RightHand,
        Some("left-foot") => Inspection::LeftFoot,
        Some("right-foot") => Inspection::RightFoot,
        _ => panic!("expected left, right, left-foot or right-foot"),
    };
    let expected = Camera {
        distance: view.distance(),
        ..Camera::default()
    }
    .aim(view, &character)
    .uniform(384, 384)
    .unwrap();
    let packet = std::fs::read(&args[2]).unwrap();
    let bytes = expected
        .into_iter()
        .flat_map(f32::to_le_bytes)
        .collect::<Vec<_>>();
    assert_eq!(
        packet, bytes,
        "actual mobile camera bytes differ from desktop"
    );
    println!("Exact desktop camera match: {} bytes", bytes.len());
}
