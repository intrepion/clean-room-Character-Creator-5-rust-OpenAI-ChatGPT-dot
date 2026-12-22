use formwright_engine::{Character, Command, Editor, Joint};
use formwright_geometry::{character_glb, rigged_character_glb};
#[test]
fn skinned_glb_has_real_joint_attributes_skin_and_bind_matrices() {
    let mut e = Editor::new(Character::default());
    e.apply(Command::SetJoint(Joint::LeftArmRaise, 600))
        .unwrap();
    e.apply(Command::SetJoint(Joint::LeftElbowBend, 450))
        .unwrap();
    let bytes = rigged_character_glb(e.character()).unwrap();
    assert_eq!(&bytes[..4], b"glTF");
    let len = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
    let json = std::str::from_utf8(&bytes[20..20 + len]).unwrap();
    for key in [
        "\"JOINTS_0\"",
        "\"WEIGHTS_0\"",
        "\"skins\"",
        "\"inverseBindMatrices\"",
        "\"MAT4\"",
        "\"Left elbow\"",
        "\"Right shoulder\"",
    ] {
        assert!(json.contains(key), "missing {key}");
    }
    let static_bytes = character_glb(e.character()).unwrap();
    assert_ne!(bytes, static_bytes);
    assert_eq!(
        bytes,
        rigged_character_glb(&Character::decode(&e.character().encode()).unwrap()).unwrap()
    );
}

#[test]
fn elbow_can_bend_under_an_unrotated_parent() {
    let mut e = Editor::default();
    e.apply(Command::SetJoint(Joint::LeftElbowBend, 450))
        .unwrap();
    let pose = formwright_geometry::character_scene(e.character()).unwrap();
    let neutral = formwright_geometry::character_scene(&Character::default()).unwrap();
    assert_ne!(
        pose.parts[0].mesh.positions,
        neutral.parts[0].mesh.positions
    );
    assert!(rigged_character_glb(e.character()).is_some());
}

#[test]
fn spine_and_independent_leg_joints_affect_the_full_body_skin() {
    let neutral = formwright_geometry::character_scene(&Character::default()).unwrap();
    let mut e = Editor::default();
    e.apply(Command::SetJoint(Joint::LeftHipFlex, 400)).unwrap();
    e.apply(Command::SetJoint(Joint::LeftKneeBend, 600))
        .unwrap();
    let posed = formwright_geometry::character_scene(e.character()).unwrap();
    let count = neutral.parts[0]
        .mesh
        .positions
        .iter()
        .zip(&posed.parts[0].mesh.positions)
        .filter(|(p, q)| p[0] < -0.04 && p[1] < 0.7 && (p[2] - q[2]).abs() > 0.05)
        .count();
    assert!(count > 200);
    for (p, q) in neutral.parts[0]
        .mesh
        .positions
        .iter()
        .zip(&posed.parts[0].mesh.positions)
    {
        if p[0] > 0.05 && p[1] < 0.7 {
            assert_eq!(p, q);
        }
    }
    e.apply(Command::SetJoint(Joint::SpineYaw, 300)).unwrap();
    let torso = formwright_geometry::character_scene(e.character()).unwrap();
    assert_ne!(posed.parts[0].mesh.positions, torso.parts[0].mesh.positions);
    let bytes = rigged_character_glb(e.character()).unwrap();
    let len = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
    let json = std::str::from_utf8(&bytes[20..20 + len]).unwrap();
    for name in ["Spine", "Left hip", "Left knee", "Right hip", "Right knee"] {
        assert!(json.contains(name));
    }
}
