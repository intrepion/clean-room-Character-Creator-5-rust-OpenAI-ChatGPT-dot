mod common;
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
    let mut e = Editor::default();
    let before = character_scene(e.character()).unwrap();
    e.apply(Command::SetJoint(Joint::LeftArmRaise, 650))
        .unwrap();
    e.apply(Command::SetJoint(Joint::LeftElbowBend, 800))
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
            let Some(&i) = map.get(&p.map(f32::to_bits)) else {
                assert_eq!(name, "Fitted top");
                let (a, b, t) = common::clipped_anchor(old_skin, *p, clearance)
                    .expect("valid clipped bind edge");
                let body = std::array::from_fn::<_, 3, _>(|j| {
                    new_skin.positions[a][j]
                        + (new_skin.positions[b][j] - new_skin.positions[a][j]) * t
                });
                let normal = std::array::from_fn::<_, 3, _>(|j| {
                    new_skin.normals[a][j] + (new_skin.normals[b][j] - new_skin.normals[a][j]) * t
                });
                let projection = (0..3).map(|j| (q[j] - body[j]) * normal[j]).sum::<f32>();
                assert!(
                    projection > clearance * 0.5 && projection < clearance * 1.3,
                    "clipped neckline clearance {projection}"
                );
                let expected = std::array::from_fn::<_, 3, _>(|j| body[j] + clearance * normal[j]);
                let error = (0..3)
                    .map(|j| (q[j] - expected[j]).powi(2))
                    .sum::<f32>()
                    .sqrt();
                assert!(error < 0.0015, "clipped posed edge detached {error}");
                continue;
            };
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
