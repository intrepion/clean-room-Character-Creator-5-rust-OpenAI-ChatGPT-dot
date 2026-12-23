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

#[test]
fn distal_joints_bend_hand_and_foot_independently() {
    let neutral = formwright_geometry::character_scene(&Character::default()).unwrap();
    let mut e = Editor::default();
    e.apply(Command::SetJoint(Joint::LeftWristFlex, 400))
        .unwrap();
    e.apply(Command::SetJoint(Joint::LeftAnkleFlex, 300))
        .unwrap();
    let pose = formwright_geometry::character_scene(e.character()).unwrap();
    let (mut hand, mut foot) = (0, 0);
    for (p, q) in neutral.parts[0]
        .mesh
        .positions
        .iter()
        .zip(&pose.parts[0].mesh.positions)
    {
        if p[0] > 0.05 && (p[1] < 0.2 || (p[0] > 0.3 && p[1] < 0.95)) {
            assert_eq!(p, q);
        }
        if p[0] < -0.30 && p[1] < 0.86 && (p[2] - q[2]).abs() > 0.02 {
            hand += 1;
        }
        if p[0] < -0.04 && p[1] < 0.08 && p[2] > 0.10 && (p[1] - q[1]).abs() > 0.02 {
            foot += 1;
        }
    }
    assert!(hand > 100 && foot > 100, "hand {hand}, foot {foot}");
    e.apply(Command::SetJoint(Joint::SpineBend, 250)).unwrap();
    let later = formwright_geometry::character_scene(e.character()).unwrap();
    assert_ne!(later.parts[0].mesh.positions, pose.parts[0].mesh.positions);
    let glb = rigged_character_glb(e.character()).unwrap();
    let len = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
    let json = std::str::from_utf8(&glb[20..20 + len]).unwrap();
    for name in ["Left wrist", "Right wrist", "Left ankle", "Right ankle"] {
        assert!(json.contains(name));
    }
}

#[test]
fn hand_curl_moves_the_digits_not_the_other_hand() {
    let neutral = formwright_geometry::character_scene(&Character::default()).unwrap();
    let mut e = Editor::default();
    e.apply(Command::SetJoint(Joint::LeftFingerCurl, 650))
        .unwrap();
    let posed = formwright_geometry::character_scene(e.character()).unwrap();
    let mut moved = 0;
    for (p, q) in neutral.parts[0]
        .mesh
        .positions
        .iter()
        .zip(&posed.parts[0].mesh.positions)
    {
        if p[0] > 0. || p[1] > 1.0 || p[1] < 0.65 {
            assert_eq!(p, q);
        }
        if p[0] < -0.3 && p[1] < 0.84 && (q[2] - p[2]).abs() > 0.015 {
            moved += 1;
        }
    }
    assert!(moved > 100, "moved {moved}");
    let rig = rigged_character_glb(e.character()).unwrap();
    let len = u32::from_le_bytes(rig[12..16].try_into().unwrap()) as usize;
    let json = std::str::from_utf8(&rig[20..20 + len]).unwrap();
    for name in [
        "Left index base",
        "Left index tip",
        "Right thumb base",
        "Right thumb tip",
    ] {
        assert!(json.contains(name));
    }
}

#[test]
fn both_thumb_controls_remain_local_under_extreme_morphs() {
    use formwright_engine::Morph;
    let mut e = Editor::default();
    for (m, v) in [
        (Morph::Height, 1000),
        (Morph::LegLength, -1000),
        (Morph::ShoulderWidth, 1000),
        (Morph::BodyMass, -1000),
    ] {
        e.apply(Command::SetMorph(m, v)).unwrap();
    }
    let neutral = formwright_geometry::character_scene(e.character()).unwrap();
    for (joint, sign) in [(Joint::LeftThumbCurl, -1.), (Joint::RightThumbCurl, 1.)] {
        e.apply(Command::SetJoint(joint, 650)).unwrap();
        let posed = formwright_geometry::character_scene(e.character()).unwrap();
        let mut moving = 0;
        for (p, q) in neutral.parts[0]
            .mesh
            .positions
            .iter()
            .zip(&posed.parts[0].mesh.positions)
        {
            if p[0] * sign < 0. {
                assert_eq!(p, q);
            }
            if (p[2] - q[2]).abs() > 0.004 {
                moving += 1;
            }
            assert!(q.iter().all(|v| v.is_finite()));
        }
        assert!(moving > 20, "moving thumb vertices: {moving}");
        e.apply(Command::SetJoint(joint, 0)).unwrap();
    }
}

#[test]
fn mirror_pose_moves_corresponding_other_limbs_and_reset_restores_mesh() {
    let neutral = Character::default();
    let base = formwright_geometry::character_scene(&neutral).unwrap();
    let mut e = Editor::default();
    e.apply(Command::SetJoint(Joint::LeftElbowBend, 600))
        .unwrap();
    e.apply(Command::SetJoint(Joint::LeftKneeBend, 500))
        .unwrap();
    e.apply(Command::SetJoint(Joint::LeftFingerCurl, 550))
        .unwrap();
    let left = formwright_geometry::character_scene(e.character()).unwrap();
    assert!(e.mirror_pose());
    let right = formwright_geometry::character_scene(e.character()).unwrap();
    let mut count = [[0usize; 2]; 2];
    for ((p, a), b) in base.parts[0]
        .mesh
        .positions
        .iter()
        .zip(&left.parts[0].mesh.positions)
        .zip(&right.parts[0].mesh.positions)
    {
        let zone = if p[0].abs() > 0.29 && p[1] < 0.96 {
            0
        } else if p[0].abs() > 0.05 && p[1] < 0.46 {
            1
        } else {
            continue;
        };
        let moved =
            |q: &[f32; 3]| p.iter().zip(q).map(|(a, b)| (a - b).powi(2)).sum::<f32>() > 0.0004;
        if p[0] < 0. {
            assert!(!moved(b));
            if moved(a) {
                count[zone][0] += 1;
            }
        } else {
            assert!(!moved(a));
            if moved(b) {
                count[zone][1] += 1;
            }
        }
    }
    assert!(count.iter().flatten().all(|&n| n > 100), "{count:?}");
    assert!(rigged_character_glb(e.character()).is_some());
    assert!(e.reset_pose());
    assert_eq!(character_glb(e.character()), character_glb(&neutral));
}

#[test]
fn arm_length_morph_keeps_opposite_arm_and_legs_still_when_bending() {
    use formwright_engine::Morph;
    use formwright_geometry::character_scene;
    let mut e = Editor::default();
    for amount in [-1000, 1000] {
        e.apply(Command::SetMorph(Morph::ArmLength, amount))
            .unwrap();
        e.reset_pose();
        let neutral = character_scene(e.character()).unwrap();
        e.apply(Command::SetJoint(Joint::LeftElbowBend, 450))
            .unwrap();
        e.apply(Command::SetJoint(Joint::LeftWristFlex, 200))
            .unwrap();
        let posed = character_scene(e.character()).unwrap();
        let mut moved = 0;
        for (p, q) in neutral.parts[0]
            .mesh
            .positions
            .iter()
            .zip(&posed.parts[0].mesh.positions)
        {
            if p[0] > 0.3 && p[1] < 0.99 || p[1] < 0.3 {
                assert_eq!(p, q);
            }
            if p[0] < -0.3 && p[1] < 0.99 && (p[2] - q[2]).abs() > 0.03 {
                moved += 1;
            }
        }
        assert!(moved > 80, "arm did not bend");
        let a = &neutral
            .parts
            .iter()
            .find(|p| p.material.name == "Natural fingernail plates")
            .unwrap()
            .mesh
            .positions;
        let b = &posed
            .parts
            .iter()
            .find(|p| p.material.name == "Natural fingernail plates")
            .unwrap()
            .mesh
            .positions;
        assert_eq!(&a[60..], &b[60..]);
        assert!(
            a[..60]
                .iter()
                .zip(&b[..60])
                .all(|(p, q)| (p[2] - q[2]).abs() > 0.02)
        );
        assert!(rigged_character_glb(e.character()).is_some());
    }
}

#[test]
fn hand_inspection_is_mirrored_and_tracks_deformed_wrist_chain() {
    use formwright_engine::{Command, Editor, Joint, Morph};
    use formwright_geometry::{character_scene, hand_view_target};
    let mut e = Editor::default();
    let left = hand_view_target(e.character(), true);
    let right = hand_view_target(e.character(), false);
    assert_eq!(left, [-right[0], right[1], right[2]]);
    assert!(left[0] < -0.35 && left[1] > 0.8);
    e.apply(Command::SetMorph(Morph::ArmLength, 1000)).unwrap();
    let long = hand_view_target(e.character(), true);
    assert!(long[1] < left[1] - 0.04);
    let long_right = hand_view_target(e.character(), false);
    for (joint, val) in [
        (Joint::LeftArmRaise, 300),
        (Joint::LeftElbowBend, 650),
        (Joint::LeftWristFlex, 300),
    ] {
        e.apply(Command::SetJoint(joint, val)).unwrap();
    }
    let posed = hand_view_target(e.character(), true);
    assert!(posed.iter().all(|v| v.is_finite()));
    assert!((posed[2] - long[2]).abs() > 0.05);
    assert_eq!(hand_view_target(e.character(), false), long_right);
    let scene = character_scene(e.character()).unwrap();
    let plates = &scene
        .parts
        .iter()
        .find(|p| p.material.name == "Natural fingernail plates")
        .unwrap()
        .mesh
        .positions;
    for (center, points) in [(posed, &plates[..60]), (long_right, &plates[60..])] {
        assert!(
            points.iter().all(|point| {
                let distance = point
                    .iter()
                    .zip(center)
                    .map(|(a, b)| (a - b).powi(2))
                    .sum::<f32>()
                    .sqrt();
                distance < 0.14
            }),
            "nail plate is outside hand inspection center"
        );
    }
}

#[test]
fn foot_inspection_tracks_each_posed_ankle_and_nail_plates() {
    use formwright_engine::{Command, Editor, Joint, Morph};
    use formwright_geometry::{character_scene, foot_view_target};
    let mut e = Editor::default();
    let left = foot_view_target(e.character(), true);
    let right = foot_view_target(e.character(), false);
    assert_eq!(left, [-right[0], right[1], right[2]]);
    assert!(left[0] < -0.09 && (0.03..0.08).contains(&left[1]));
    e.apply(Command::SetMorph(Morph::Height, 1000)).unwrap();
    e.apply(Command::SetMorph(Morph::LegLength, 1000)).unwrap();
    e.apply(Command::SetMorph(Morph::HipWidth, 1000)).unwrap();
    let broad = foot_view_target(e.character(), true);
    assert!(broad[0] < left[0] && broad[1] > left[1]);
    let neutral_right = foot_view_target(e.character(), false);
    for (joint, val) in [
        (Joint::LeftHipFlex, 550),
        (Joint::LeftKneeBend, 600),
        (Joint::LeftAnkleFlex, 300),
    ] {
        e.apply(Command::SetJoint(joint, val)).unwrap();
    }
    let posed = foot_view_target(e.character(), true);
    assert!(posed.iter().all(|v| v.is_finite()));
    assert!((posed[2] - broad[2]).abs() > 0.05);
    assert_eq!(foot_view_target(e.character(), false), neutral_right);
    let scene = character_scene(e.character()).unwrap();
    let plates = &scene
        .parts
        .iter()
        .find(|p| p.material.name == "Natural toenail plates")
        .unwrap()
        .mesh
        .positions;
    for (center, points) in [(posed, &plates[..90]), (neutral_right, &plates[90..])] {
        assert!(points.iter().all(|point| {
            point
                .iter()
                .zip(center)
                .map(|(a, b)| (a - b).powi(2))
                .sum::<f32>()
                .sqrt()
                < 0.18
        }));
    }
}

#[test]
fn optional_expression_rig_contains_editable_lids_without_changing_default_export() {
    use formwright_engine::{Character, Command, Editor, Morph};
    use formwright_geometry::{expression_rigged_character_glb, rigged_character_glb};
    let mut editor = Editor::default();
    editor
        .apply(Command::SetMorph(Morph::LidClosure, 500))
        .unwrap();
    let before = editor.character().encode();
    let standard = rigged_character_glb(editor.character()).unwrap();
    let bytes = expression_rigged_character_glb(editor.character()).unwrap();
    let len = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
    let json = std::str::from_utf8(&bytes[20..20 + len]).unwrap();
    assert!(json.contains(r#""targetNames":["Eyes open","Eyes closed","Alert"]"#));
    assert!(json.contains(r#""weights":[0,0,0]"#));
    assert!(json.contains(r#""targets":["#));
    assert_eq!(editor.character().encode(), before);
    assert_eq!(rigged_character_glb(editor.character()).unwrap(), standard);
    assert_ne!(bytes, standard);
    assert!(expression_rigged_character_glb(&Character::default()).is_some());
}

#[test]
fn lower_body_inspection_tracks_hips_and_both_posed_foot_targets() {
    use formwright_engine::Morph;
    use formwright_geometry::{foot_view_target, lower_body_view_target};
    let mut e = Editor::default();
    let neutral = lower_body_view_target(e.character());
    assert!(neutral[0].abs() < 1e-6);
    assert!((neutral[1] - 0.4775).abs() < 1e-5);
    e.apply(Command::SetMorph(Morph::Height, 800)).unwrap();
    e.apply(Command::SetMorph(Morph::LegLength, 600)).unwrap();
    let long = lower_body_view_target(e.character());
    assert!(long[1] > neutral[1] + 0.045);
    e.apply(Command::SetJoint(Joint::LeftHipAbduction, 450))
        .unwrap();
    e.apply(Command::SetJoint(Joint::LeftHipFlex, 450)).unwrap();
    e.apply(Command::SetJoint(Joint::LeftKneeBend, 200))
        .unwrap();
    let left = foot_view_target(e.character(), true);
    let right = foot_view_target(e.character(), false);
    let posed = lower_body_view_target(e.character());
    let hip_y = (0.91 + 0.08 * 0.6) * 1.08;
    let expected = [
        (left[0] + right[0]) * 0.25,
        (2. * hip_y + left[1] + right[1]) * 0.25,
        (-0.014 + left[2] + right[2]) * 0.25,
    ];
    for (a, b) in posed.into_iter().zip(expected) {
        assert!((a - b).abs() < 1e-6);
    }
    assert!((posed[0] - long[0]).abs() > 0.02);
    assert!((posed[2] - long[2]).abs() > 0.02);
    assert!(e.mirror_pose());
    let reflected = lower_body_view_target(e.character());
    assert!((posed[0] + reflected[0]).abs() < 1e-6);
    assert!((posed[1] - reflected[1]).abs() < 1e-6);
    assert!((posed[2] - reflected[2]).abs() < 1e-6);
}

#[test]
fn editable_rest_cage_morph_export_is_opt_in_and_preserves_working_state() {
    use formwright_engine::Morph;
    use formwright_geometry::{body_glb, body_morph_glb, rigged_character_glb};
    let mut e = Editor::default();
    e.apply(Command::SetMorph(Morph::JawWidth, 350)).unwrap();
    e.apply(Command::SetJoint(Joint::LeftElbowBend, 450))
        .unwrap();
    let prior = e.character().encode();
    let ordinary = body_glb(e.character());
    let rigged = rigged_character_glb(e.character()).unwrap();
    let bytes = body_morph_glb(e.character(), Morph::JawWidth).unwrap();
    let n = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
    let json = std::str::from_utf8(&bytes[20..20 + n]).unwrap();
    assert!(json.contains(r#""weights":[0,0]"#));
    assert!(json.contains(r#""targetNames":["JawWidth Minimum","JawWidth Maximum"]"#));
    assert!(json.contains(r#""targets":["#));
    assert!(!json.contains(r#""skins":"#));
    assert!(json.contains("Original editable rest cage"));
    assert_eq!(e.character().encode(), prior);
    assert_eq!(body_glb(e.character()), ordinary);
    assert_eq!(rigged_character_glb(e.character()).unwrap(), rigged);
    assert_eq!(
        body_morph_glb(e.character(), Morph::JawWidth).unwrap(),
        bytes
    );
    e.apply(Command::SetJoint(Joint::LeftElbowBend, 0)).unwrap();
    assert_eq!(
        body_morph_glb(e.character(), Morph::JawWidth).unwrap(),
        bytes
    );
}

#[test]
fn every_authored_shape_field_has_a_stable_rest_cage_pair() {
    use formwright_engine::Morph;
    use formwright_geometry::body_morph_glb;
    for field in Morph::ALL {
        let mut e = Editor::default();
        e.apply(Command::SetMorph(Morph::Height, 300)).unwrap();
        e.apply(Command::SetMorph(Morph::HeadWidth, -250)).unwrap();
        e.apply(Command::SetMorph(field, 1000)).unwrap();
        // At the positive endpoint one of the two exported deltas is zero.
        let bytes = body_morph_glb(e.character(), field).expect("stable fixed topology");
        let n = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
        let json = std::str::from_utf8(&bytes[20..20 + n]).unwrap();
        assert!(json.contains(&format!(
            r#""targetNames":["{field:?} Minimum","{field:?} Maximum"]"#
        )));
        assert!(json.contains(r#""weights":[0,0]"#));
    }
}
