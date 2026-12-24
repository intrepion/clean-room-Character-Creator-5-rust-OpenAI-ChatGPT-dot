use formwright_engine::{Character, Command, Editor, Joint, Morph};
use formwright_geometry::{character_glb, character_scene};
#[test]
fn shared_pose_deforms_head_and_one_arm_without_changing_mesh_topology() {
    let neutral = character_scene(&Character::default()).unwrap();
    let mut editor = Editor::default();
    editor
        .apply(Command::SetJoint(Joint::LeftArmRaise, 600))
        .unwrap();
    editor
        .apply(Command::SetJoint(Joint::LeftElbowBend, 750))
        .unwrap();
    let posed = character_scene(editor.character()).unwrap();
    for (before, after) in neutral.parts.iter().zip(&posed.parts) {
        assert_eq!(before.mesh.indices, after.mesh.indices);
        assert_eq!(before.mesh.uvs, after.mesh.uvs);
        assert!(
            after
                .mesh
                .normals
                .iter()
                .all(|n| (n.iter().map(|x| x * x).sum::<f32>() - 1.).abs() < 0.001)
        );
        for (p, q) in before.mesh.positions.iter().zip(&after.mesh.positions) {
            if p[0] > 0.25 || p[1] < 0.50 {
                assert_eq!(p, q, "opposite arm or lower body changed");
            }
        }
    }
    let skin = &neutral.parts[0].mesh;
    let posed_skin = &posed.parts[0].mesh;
    let moved = skin
        .positions
        .iter()
        .zip(&posed_skin.positions)
        .filter(|(p, q)| p[0] < -0.30 && p[1] < 0.94 && q[2] > p[2] + 0.10 && q[1] > p[1] + 0.1)
        .count();
    assert!(moved > 100, "left forearm did not move convincingly");
    editor
        .apply(Command::SetJoint(Joint::HeadYaw, 400))
        .unwrap();
    let turned = character_scene(editor.character()).unwrap();
    for name in [
        "Iris",
        "Pupil",
        "Eyelid skin",
        "Original sculpted hair",
        "Eyebrows",
        "Lips",
    ] {
        let a = posed
            .parts
            .iter()
            .find(|p| p.material.name == name)
            .unwrap();
        let b = turned
            .parts
            .iter()
            .find(|p| p.material.name == name)
            .unwrap();
        assert_ne!(a.mesh.positions, b.mesh.positions, "{name}");
    }
    let snapshot = editor.character().encode();
    let bytes = character_glb(editor.character()).unwrap();
    assert_eq!(
        bytes,
        character_glb(&Character::decode(&snapshot).unwrap()).unwrap()
    );
    assert_ne!(bytes, character_glb(&Character::default()).unwrap());
}
#[test]
fn extreme_morph_poses_still_produce_finite_meshes() {
    for value in [-1000, 1000] {
        let mut e = Editor::default();
        for m in Morph::ALL {
            e.apply(Command::SetMorph(m, value)).unwrap();
        }
        for j in Joint::ALL {
            e.apply(Command::SetJoint(j, j.range().1)).unwrap();
        }
        let scene = character_scene(e.character()).unwrap();
        assert!(
            scene
                .parts
                .iter()
                .all(|p| p.mesh.positions.iter().flatten().all(|v| v.is_finite()))
        );
    }
}
#[test]
fn fitted_shells_keep_the_same_rotated_skin_anchor_when_posed() {
    use std::collections::BTreeMap;
    for outfit in 0..formwright_engine::Appearance::Outfit.count() {
        let mut e = Editor::default();
        e.apply(Command::SetAppearance(
            formwright_engine::Appearance::Outfit,
            outfit,
        ))
        .unwrap();
        let before = character_scene(e.character()).unwrap();
        e.apply(Command::SetJoint(Joint::LeftArmRaise, 650))
            .unwrap();
        e.apply(Command::SetJoint(Joint::LeftElbowBend, 800))
            .unwrap();
        e.apply(Command::SetJoint(Joint::LeftHipFlex, 300)).unwrap();
        e.apply(Command::SetJoint(Joint::LeftKneeBend, 450))
            .unwrap();
        let after = character_scene(e.character()).unwrap();
        let old_skin = &before.parts[0].mesh;
        let new_skin = &after.parts[0].mesh;
        for (name, clearance) in [("Fitted top", 0.008), ("Fitted bottoms", 0.004)] {
            let old = before
                .parts
                .iter()
                .find(|p| p.material.name == name)
                .unwrap();
            let new = after
                .parts
                .iter()
                .find(|p| p.material.name == name)
                .unwrap();
            let map: BTreeMap<_, _> = old_skin
                .positions
                .iter()
                .zip(&old_skin.normals)
                .enumerate()
                .map(|(i, (p, n))| {
                    (
                        std::array::from_fn::<_, 3, _>(|j| (p[j] + n[j] * clearance).to_bits()),
                        i,
                    )
                })
                .collect();
            for (p, q) in old.mesh.positions.iter().zip(&new.mesh.positions) {
                let i = *map
                    .get(&p.map(f32::to_bits))
                    .expect("shared exact skin anchor");
                let offset = std::array::from_fn::<_, 3, _>(|j| q[j] - new_skin.positions[i][j]);
                let projection = offset
                    .iter()
                    .zip(new_skin.normals[i])
                    .map(|(a, b)| a * b)
                    .sum::<f32>();
                assert!(
                    projection > clearance * 0.55 && projection <= clearance + 0.00002,
                    "invalid linear-blend shell clearance"
                );
                assert!(
                    offset
                        .iter()
                        .zip(new_skin.normals[i])
                        .all(|(a, b)| (a - b * projection).abs() < 0.00002),
                    "posed garment detached from its anchor"
                );
            }
        }
    }
}

#[test]
fn forearm_twist_rotates_each_hand_about_its_mirrored_bind_axis_without_moving_other_lanes() {
    let neutral = character_scene(&Character::default()).unwrap();
    let mut editor = Editor::default();
    for (joint, sign) in [
        (Joint::LeftForearmTwist, -1.),
        (Joint::RightForearmTwist, 1.),
    ] {
        editor.apply(Command::SetJoint(joint, 700)).unwrap();
        let posed = character_scene(editor.character()).unwrap();
        let pivot = [sign * 0.326, 0.915, 0.];
        let axis0 = [sign * (0.326 - 0.258), 0.915 - 1.095, 0.];
        let length = (axis0.iter().map(|v| v * v).sum::<f32>()).sqrt();
        // Axial rotation is a pseudovector: reflection reverses the
        // direction sign in addition to mirroring the bind-space vector.
        let axis = axis0.map(|v| -sign * v / length);
        let (s, c) = 70f32.to_radians().sin_cos();
        let mut hand = 0;
        let mut moved = 0;
        for (a, b) in neutral.parts.iter().zip(&posed.parts) {
            assert_eq!(a.mesh.indices, b.mesh.indices);
            assert_eq!(a.mesh.uvs, b.mesh.uvs);
            for (&p, &q) in a.mesh.positions.iter().zip(&b.mesh.positions) {
                if p[0] * sign < 0.20 || p[1] > 1.00 || p[1] < 0.65 {
                    assert_eq!(p, q, "unrelated vertex changed: {p:?}");
                }
                if p[0] * sign > 0.28 && (0.65..0.82).contains(&p[1]) {
                    let v = std::array::from_fn::<_, 3, _>(|i| p[i] - pivot[i]);
                    let cross = [
                        axis[1] * v[2] - axis[2] * v[1],
                        axis[2] * v[0] - axis[0] * v[2],
                        axis[0] * v[1] - axis[1] * v[0],
                    ];
                    let dot = axis.iter().zip(v).map(|(a, b)| a * b).sum::<f32>();
                    let expected = std::array::from_fn::<_, 3, _>(|i| {
                        pivot[i] + v[i] * c + cross[i] * s + axis[i] * dot * (1. - c)
                    });
                    let error = q
                        .iter()
                        .zip(expected)
                        .map(|(a, b)| (a - b).powi(2))
                        .sum::<f32>()
                        .sqrt();
                    assert!(
                        error < 0.00001,
                        "distal hand not rotated about its bind axis: {p:?} -> {q:?}, expected {expected:?}, error {error}"
                    );
                    hand += 1;
                    if p.iter()
                        .zip(q)
                        .map(|(a, b)| (a - b).powi(2))
                        .sum::<f32>()
                        .sqrt()
                        > 0.01
                    {
                        moved += 1;
                    }
                }
            }
        }
        assert!(
            hand > 100 && moved > 100,
            "twist insufficient: {hand} hand, {moved} moved"
        );
        assert!(editor.reset_pose());
        assert_eq!(
            character_glb(editor.character()),
            character_glb(&Character::default())
        );
    }
}

#[test]
fn hip_abduction_widens_each_stance_lane_about_the_authored_hip_pivot() {
    let neutral = character_scene(&Character::default()).unwrap();
    let mut editor = Editor::default();
    for (joint, sign) in [
        (Joint::LeftHipAbduction, -1.),
        (Joint::RightHipAbduction, 1.),
    ] {
        editor.apply(Command::SetJoint(joint, 450)).unwrap();
        let posed = character_scene(editor.character()).unwrap();
        let pivot = [sign * 0.086, 0.91, -0.007];
        let (sin, cos) = (sign * 45f32.to_radians()).sin_cos();
        let mut distal = 0;
        let mut widened = 0;
        for (a, b) in neutral.parts.iter().zip(&posed.parts) {
            assert_eq!(a.mesh.indices, b.mesh.indices);
            assert_eq!(a.mesh.uvs, b.mesh.uvs);
            for (&p, &q) in a.mesh.positions.iter().zip(&b.mesh.positions) {
                if (p[0] * sign < -0.04 && p[1] < 0.85) || p[1] > 0.98 {
                    assert_eq!(p, q, "unrelated lane changed: {p:?}");
                }
                if p[0] * sign > 0.015 && p[1] < 0.50 && a.material.name == "Skin palette" {
                    let x = p[0] - pivot[0];
                    let y = p[1] - pivot[1];
                    let expected = [
                        pivot[0] + x * cos - y * sin,
                        pivot[1] + x * sin + y * cos,
                        p[2],
                    ];
                    let error = q
                        .iter()
                        .zip(expected)
                        .map(|(a, b)| (a - b).powi(2))
                        .sum::<f32>()
                        .sqrt();
                    assert!(
                        error < 0.00001,
                        "distal leg does not follow hip pivot: {p:?} -> {q:?}, expected {expected:?}"
                    );
                    distal += 1;
                    if (q[0] - p[0]) * sign > 0.20 {
                        widened += 1;
                    }
                }
            }
        }
        assert!(
            distal > 300 && widened > 300,
            "stance change {distal}, {widened}"
        );
        assert!(editor.reset_pose());
        assert_eq!(
            character_glb(editor.character()),
            character_glb(&Character::default())
        );
    }
}

#[test]
fn head_pitch_rotates_facial_parts_about_the_existing_head_pivot() {
    let neutral = character_scene(&Character::default()).unwrap();
    for pitch in [-300, 300] {
        let mut e = Editor::default();
        e.apply(Command::SetJoint(Joint::HeadPitch, pitch)).unwrap();
        let posed = character_scene(e.character()).unwrap();
        let (s, c) = (f32::from(pitch) * 0.1).to_radians().sin_cos();
        for (a, b) in neutral.parts.iter().zip(&posed.parts) {
            assert_eq!(a.mesh.indices, b.mesh.indices);
            assert_eq!(a.mesh.uvs, b.mesh.uvs);
            if [
                "Iris",
                "Pupil",
                "Eyebrows",
                "Lips",
                "Original sculpted hair",
            ]
            .contains(&a.material.name)
            {
                for (p, q) in a.mesh.positions.iter().zip(&b.mesh.positions) {
                    let y = p[1] - 1.48;
                    let z = p[2] + 0.010;
                    let expected = [p[0], 1.48 + c * y - s * z, -0.010 + s * y + c * z];
                    assert!(
                        expected.iter().zip(q).all(|(x, y)| (x - y).abs() < 3e-5),
                        "{} {p:?} {q:?}",
                        a.material.name
                    );
                }
            }
            if a.material.name == "Skin palette" {
                for (p, q) in a.mesh.positions.iter().zip(&b.mesh.positions) {
                    if p[1] < 1.3 {
                        assert_eq!(p, q);
                    }
                }
            }
        }
        assert!(formwright_geometry::rigged_character_glb(e.character()).is_some());
    }
}

#[test]
fn head_roll_rotates_in_local_plane_and_composes_with_pitch_yaw() {
    let neutral = character_scene(&Character::default()).unwrap();
    for (yaw, pitch, roll) in [(0, 0, -250), (0, 0, 250), (350, 300, 250)] {
        let mut e = Editor::default();
        for (j, v) in [
            (Joint::HeadYaw, yaw),
            (Joint::HeadPitch, pitch),
            (Joint::HeadRoll, roll),
        ] {
            e.apply(Command::SetJoint(j, v)).unwrap();
        }
        let pose = character_scene(e.character()).unwrap();
        let (sr, cr) = (f32::from(roll) * 0.1).to_radians().sin_cos();
        let (sp, cp) = (f32::from(pitch) * 0.1).to_radians().sin_cos();
        let (sy, cy) = (f32::from(yaw) * 0.1).to_radians().sin_cos();
        for (a, b) in neutral.parts.iter().zip(&pose.parts) {
            assert_eq!(a.mesh.indices, b.mesh.indices);
            assert_eq!(a.mesh.uvs, b.mesh.uvs);
            if [
                "Iris",
                "Pupil",
                "Eyebrows",
                "Lips",
                "Original sculpted hair",
            ]
            .contains(&a.material.name)
            {
                for (p, q) in a.mesh.positions.iter().zip(&b.mesh.positions) {
                    let [x, y, z] = [p[0], p[1] - 1.48, p[2] + 0.010];
                    let [x, y, z] = [cr * x - sr * y, sr * x + cr * y, z];
                    let [x, y, z] = [x, cp * y - sp * z, sp * y + cp * z];
                    let expected = [cy * x + sy * z, 1.48 + y, -0.010 - sy * x + cy * z];
                    assert!(
                        expected.iter().zip(q).all(|(x, y)| (x - y).abs() < 4e-5),
                        "{} {p:?} {q:?} {expected:?}",
                        a.material.name
                    );
                }
            }
            if a.material.name == "Skin palette" {
                for (p, q) in a.mesh.positions.iter().zip(&b.mesh.positions) {
                    if p[1] < 1.3 {
                        assert_eq!(p, q);
                    }
                }
            }
        }
        assert!(formwright_geometry::rigged_character_glb(e.character()).is_some());
    }
}
