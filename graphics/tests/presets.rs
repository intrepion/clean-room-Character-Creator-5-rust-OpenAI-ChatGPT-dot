use formwright_engine::{Appearance, Command, Editor, ProportionPreset};
use formwright_geometry::{character_glb, character_scene, rigged_character_glb};

#[test]
fn every_starting_shape_has_distinct_valid_scene_for_each_outfit() {
    use std::collections::HashSet;
    let mut shapes = HashSet::new();
    let mut dimensions = Vec::new();
    for preset in ProportionPreset::ALL {
        let mut e = Editor::default();
        e.apply_preset(preset);
        for outfit in 0..Appearance::Outfit.count() {
            e.apply(Command::SetAppearance(Appearance::Outfit, outfit))
                .unwrap();
            let scene = character_scene(e.character()).expect("valid preset");
            for part in &scene.parts {
                assert!(!part.mesh.indices.is_empty());
                assert!(part.mesh.positions.iter().flatten().all(|p| p.is_finite()));
                assert!(part.mesh.normals.iter().flatten().all(|p| p.is_finite()));
                assert!(
                    part.mesh
                        .indices
                        .iter()
                        .all(|&i| (i as usize) < part.mesh.positions.len())
                );
            }
            if outfit == 0 {
                let mut height = f32::NEG_INFINITY;
                let mut width = 0_f32;
                for v in scene.parts.iter().flat_map(|p| &p.mesh.positions) {
                    height = height.max(v[1]);
                    width = width.max(v[0].abs());
                }
                dimensions.push((height, width));
                assert!(shapes.insert(character_glb(e.character()).unwrap()));
                assert!(rigged_character_glb(e.character()).is_some());
            }
        }
    }
    assert_eq!(shapes.len(), 4);
    assert!(dimensions[1].0 > dimensions[0].0 + 0.03);
    assert!(dimensions[3].0 < dimensions[0].0 - 0.03);
    assert!(dimensions[2].1 > dimensions[0].1 + 0.01);
}

#[test]
fn distinct_face_presets_keep_rest_cage_topology_and_export() {
    use formwright_engine::FacePreset;
    use formwright_geometry::{character_glb, rigged_character_glb, standing_body};
    let default = standing_body(&formwright_engine::Character::default());
    let mut cages = Vec::new();
    for preset in FacePreset::ALL {
        let mut editor = formwright_engine::Editor::default();
        editor.apply_face_preset(preset);
        let character = editor.character();
        let cage = standing_body(character);
        assert_eq!(cage.indices, default.indices);
        assert_eq!(cage.uvs, default.uvs);
        assert!(cage.positions.iter().flatten().all(|v| v.is_finite()));
        assert!(cages.iter().all(|prior| prior != &cage.positions));
        cages.push(cage.positions);
        assert!(character_glb(character).is_some());
        assert!(rigged_character_glb(character).is_some());
    }
}

#[test]
fn face_presets_attach_hair_and_outfits_under_compound_edits() {
    use formwright_engine::{Appearance, Command, Editor, FacePreset, Joint, Morph};
    use formwright_geometry::character_scene;
    for preset in FacePreset::ALL {
        for hair in 0..Appearance::Hair.count() {
            for outfit in 0..Appearance::Outfit.count() {
                let mut editor = Editor::default();
                for command in [
                    Command::SetMorph(Morph::Height, 600),
                    Command::SetMorph(Morph::ChestDepth, -450),
                    Command::SetMorph(Morph::JawOpening, 350),
                    Command::SetMorph(Morph::LidClosure, 250),
                    Command::SetJoint(Joint::HeadYaw, 200),
                    Command::SetJoint(Joint::LeftElbowBend, 400),
                    Command::SetAppearance(Appearance::Hair, hair),
                    Command::SetAppearance(Appearance::Outfit, outfit),
                ] {
                    editor.apply(command).unwrap();
                }
                editor.apply_face_preset(preset);
                let scene =
                    character_scene(editor.character()).expect("valid compound face preset");
                for part in &scene.parts {
                    assert!(part.mesh.positions.iter().flatten().all(|v| v.is_finite()));
                    assert!(
                        part.mesh
                            .indices
                            .iter()
                            .all(|&i| (i as usize) < part.mesh.positions.len())
                    );
                }
            }
        }
    }
}

#[test]
fn original_pose_presets_keep_valid_topology_for_all_body_and_outfit_presets() {
    use formwright_engine::PosePreset;
    for shape in ProportionPreset::ALL {
        for outfit in 0..Appearance::Outfit.count() {
            let mut e = Editor::default();
            e.apply_preset(shape);
            e.apply(Command::SetAppearance(Appearance::Outfit, outfit))
                .unwrap();
            let neutral = character_scene(e.character()).unwrap();
            let mut distinct = std::collections::HashSet::new();
            for pose in PosePreset::ALL {
                e.apply_pose_preset(pose);
                let scene = character_scene(e.character()).unwrap();
                assert_eq!(scene.parts.len(), neutral.parts.len());
                for (part, rest) in scene.parts.iter().zip(&neutral.parts) {
                    assert_eq!(part.mesh.indices, rest.mesh.indices);
                    assert_eq!(part.mesh.uvs, rest.mesh.uvs);
                    assert!(part.mesh.positions.iter().flatten().all(|x| x.is_finite()));
                    assert!(
                        part.mesh
                            .normals
                            .iter()
                            .all(|n| (n.iter().map(|x| x * x).sum::<f32>() - 1.).abs() < 0.001)
                    );
                }
                assert!(distinct.insert(character_glb(e.character()).unwrap()));
                assert!(rigged_character_glb(e.character()).is_some());
            }
        }
    }
}
