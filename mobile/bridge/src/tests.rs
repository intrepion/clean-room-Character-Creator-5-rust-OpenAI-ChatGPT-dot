use super::*;
use formwright_engine::{Appearance, Character, Command, Editor, Joint, Morph};
use std::{ptr, slice};

unsafe fn bytes(blob: *mut Blob) -> Vec<u8> {
    assert!(!blob.is_null());
    // SAFETY: the blob is live and immutable until freed below.
    unsafe {
        let bytes = slice::from_raw_parts(fw_blob_data(blob), fw_blob_len(blob)).to_vec();
        fw_blob_free(blob);
        bytes
    }
}

#[test]
fn exact_shared_model_and_exports() {
    // SAFETY: this one thread uniquely owns the allocated model and blobs.
    unsafe {
        assert_eq!(fw_abi_version(), 2);
        assert_eq!(fw_max_project_bytes(), formwright_engine::PROJECT_BYTES);
        let m = fw_new();
        assert_eq!(fw_get(m, 0, 0), 0);
        assert_eq!(fw_set(m, 0, 0, 350), 1);
        assert_eq!(fw_set(m, 1, 0, 4), 1);
        assert_eq!(fw_set(m, 2, 3, 450), 1);
        assert_eq!(fw_get(m, 0, 0), 350);
        assert_eq!(fw_get(m, 1, 0), 4);
        assert_eq!(fw_get(m, 2, 3), 450);
        let mut expected = Editor::default();
        for c in [
            Command::SetMorph(Morph::Height, 350),
            Command::SetAppearance(Appearance::Skin, 4),
            Command::SetJoint(Joint::LeftElbowBend, 450),
        ] {
            assert!(expected.apply(c).unwrap());
        }
        let saved = bytes(fw_export(m, 0));
        assert_eq!(saved, expected.character().encode());
        assert_eq!(
            bytes(fw_export(m, 1)),
            formwright_geometry::character_glb(expected.character()).unwrap()
        );
        assert_eq!(
            bytes(fw_export(m, 2)),
            formwright_geometry::rigged_character_glb(expected.character()).unwrap()
        );
        assert_eq!(
            bytes(fw_export(m, 5)),
            formwright_geometry::expression_rigged_character_glb(expected.character()).unwrap()
        );
        assert_eq!(bytes(fw_export(m, 0)), saved);
        assert_eq!(fw_undo(m), 1);
        assert_eq!(fw_get(m, 2, 3), 0);
        assert_eq!(fw_redo(m), 1);
        assert_eq!(fw_get(m, 2, 3), 450);
        let second = fw_new();
        assert_eq!(fw_restore(second, saved.as_ptr(), saved.len()), 1);
        assert_eq!(bytes(fw_export(second, 0)), saved);
        assert_eq!(fw_undo(second), 0);
        fw_free(second);
        fw_free(m);
    }
}

#[test]
fn invalid_inputs_preserve_model_and_history() {
    // SAFETY: valid handles or documented nulls, bounded valid input buffers.
    unsafe {
        let m = fw_new();
        let n = ptr::null_mut();
        assert_eq!(fw_get(n, 0, 0), i32::MIN);
        assert_eq!(fw_set(n, 0, 0, 5), -1);
        assert_eq!(fw_undo(n), -1);
        assert_eq!(fw_redo(n), -1);
        assert!(fw_export(n, 0).is_null());
        let mut corrupt = Character::default().encode();
        corrupt[0] ^= 1;
        assert_eq!(fw_restore(n, corrupt.as_ptr(), corrupt.len()), -1);
        assert_eq!(fw_restore(m, ptr::null(), 1), -1);
        assert_eq!(fw_restore(m, corrupt.as_ptr(), 0), -1);
        assert_eq!(fw_restore(m, corrupt.as_ptr(), corrupt.len()), -1);
        assert_eq!(fw_restore(m, corrupt.as_ptr(), usize::MAX), -1);
        for (kind, index, value) in [
            (9, 0, 0),
            (0, 99, 0),
            (1, 99, 0),
            (2, 99, 0),
            (0, 0, 1001),
            (0, 0, i32::MAX),
            (1, 0, -1),
            (1, 0, 255),
            (2, 3, -1),
            (2, 0, i32::MIN),
        ] {
            assert_eq!(fw_set(m, kind, index, value), -1);
        }
        for (kind, index) in [(9, 0), (0, 99), (1, 99), (2, 99)] {
            assert_eq!(fw_get(m, kind, index), i32::MIN);
        }
        assert_eq!(fw_set(m, 0, 0, 0), 0);
        assert_eq!(fw_undo(m), 0);
        assert_eq!(fw_redo(m), 0);
        assert!(fw_export(m, 4).is_null());
        assert_eq!(bytes(fw_export(m, 0)), Character::default().encode());
        assert!(fw_blob_data(ptr::null()).is_null());
        assert_eq!(fw_blob_len(ptr::null()), 0);
        fw_blob_free(ptr::null_mut());
        fw_free(n);
        fw_free(m);
    }
}

#[test]
fn every_index_and_independent_blob_lifetime() {
    // SAFETY: model and blob are live, uniquely owned, and freed exactly once.
    unsafe {
        let model = fw_new();
        let mut expected = Editor::default();
        for (index, &morph) in Morph::ALL.iter().enumerate() {
            assert_eq!(fw_set(model, 0, index as u32, 350), 1);
            assert_eq!(fw_get(model, 0, index as u32), 350);
            expected.apply(Command::SetMorph(morph, 350)).unwrap();
        }
        for (index, &appearance) in Appearance::ALL.iter().enumerate() {
            assert_eq!(fw_set(model, 1, index as u32, 1), 1);
            assert_eq!(fw_get(model, 1, index as u32), 1);
            expected
                .apply(Command::SetAppearance(appearance, 1))
                .unwrap();
        }
        for (index, &joint) in Joint::ALL.iter().enumerate() {
            assert_eq!(fw_set(model, 2, index as u32, 100), 1);
            assert_eq!(fw_get(model, 2, index as u32), 100);
            expected.apply(Command::SetJoint(joint, 100)).unwrap();
        }
        let blob = fw_export(model, 0);
        assert_eq!(fw_blob_len(blob), formwright_engine::PROJECT_BYTES);
        assert_eq!(fw_set(model, 0, 0, -100), 1);
        fw_free(model);
        assert_eq!(bytes(blob), expected.character().encode());
    }
}

#[test]
fn preview_packet_matches_shared_scene_and_survives_edits() {
    // SAFETY: model is live and unique. The returned blob is independent.
    unsafe {
        let model = fw_new();
        let packet = fw_export(model, 3);
        assert!(!packet.is_null());
        let first = bytes(packet);
        let scene = formwright_geometry::character_scene(&Character::default()).unwrap();
        let vertices: usize = scene
            .parts
            .iter()
            .map(|part| part.mesh.positions.len())
            .sum();
        let indices: usize = scene.parts.iter().map(|part| part.mesh.indices.len()).sum();
        assert_eq!(&first[..8], b"FWVIEW02");
        assert_eq!(
            u32::from_le_bytes(first[8..12].try_into().unwrap()) as usize,
            vertices
        );
        assert_eq!(
            u32::from_le_bytes(first[12..16].try_into().unwrap()) as usize,
            indices
        );
        assert_eq!(first.len(), 16 + vertices * 32 + indices * 4);
        let mut offset = 16;
        let mut idx = 16 + vertices * 32;
        let mut base = 0;
        for part in &scene.parts {
            for (i, (position, normal)) in part
                .mesh
                .positions
                .iter()
                .zip(&part.mesh.normals)
                .enumerate()
            {
                let color = std::array::from_fn::<_, 3, _>(|k| {
                    part.material.color[k] * (f32::from(part.vertex_tint(i)[k]) / 255.)
                });
                for value in position.iter().chain(normal) {
                    assert_eq!(&first[offset..offset + 4], &value.to_le_bytes());
                    offset += 4;
                }
                for value in [color[0], color[1], color[2], part.material.roughness] {
                    let actual = u16::from_le_bytes(first[offset..offset + 2].try_into().unwrap());
                    assert!((f32::from(actual) / 65535. - value).abs() <= 1. / 65535.);
                    offset += 2;
                }
            }
            for i in &part.mesh.indices {
                assert_eq!(&first[idx..idx + 4], &(base + i).to_le_bytes());
                idx += 4;
            }
            base += part.mesh.positions.len() as u32;
        }
        let before = fw_export(model, 3);
        assert_eq!(fw_set(model, 0, 0, 350), 1);
        let edited = bytes(fw_export(model, 3));
        assert_ne!(edited, first);
        assert_eq!(fw_undo(model), 1);
        assert_eq!(bytes(fw_export(model, 3)), first);
        fw_free(model);
        assert_eq!(bytes(before), first);
    }
}

#[test]
fn presets_are_bounded_and_one_undoable_edit() {
    // SAFETY: valid unique model and documented null.
    unsafe {
        let m = fw_new();
        assert_eq!(fw_preset(ptr::null_mut(), 1), -1);
        assert_eq!(fw_preset(m, 4), -1);
        assert_eq!(fw_preset(m, 0), 0);
        assert_eq!(fw_set(m, 1, 0, 4), 1);
        assert_eq!(fw_set(m, 2, 3, 400), 1);
        let old = bytes(fw_export(m, 0));
        assert_eq!(fw_preset(m, 2), 1);
        let new = bytes(fw_export(m, 0));
        assert_ne!(old, new);
        assert_eq!(fw_get(m, 1, 0), 4);
        assert_eq!(fw_get(m, 2, 3), 400);
        assert_eq!(fw_preset(m, 2), 0);
        assert_eq!(fw_undo(m), 1);
        assert_eq!(bytes(fw_export(m, 0)), old);
        assert_eq!(fw_preset(m, u32::MAX), -1);
        assert_eq!(fw_redo(m), 1);
        assert_eq!(bytes(fw_export(m, 0)), new);
        fw_free(m);
    }
}

#[test]
fn reference_changes_only_preview_and_never_export() {
    unsafe {
        let m = fw_new();
        assert_eq!(fw_reference(ptr::null_mut(), 0), -1);
        assert_eq!(fw_reference(m, 99), -1);
        assert_eq!(fw_reference(m, 0), 0);
        assert_eq!(fw_reference(m, 1), 0);
        let base = bytes(fw_export(m, 3));
        assert_eq!(fw_set(m, 0, 0, 400), 1);
        let working = bytes(fw_export(m, 0));
        let glb = bytes(fw_export(m, 1));
        let edited = bytes(fw_export(m, 3));
        assert_ne!(base, edited);
        assert_eq!(fw_reference(m, 1), 1);
        assert_eq!(fw_reference(m, 2), 1);
        assert_eq!(bytes(fw_export(m, 3)), base);
        assert_eq!(bytes(fw_export(m, 0)), working);
        assert_eq!(bytes(fw_export(m, 1)), glb);
        assert_eq!(fw_reference(m, 1), 1);
        assert_eq!(bytes(fw_export(m, 3)), edited);
        assert_eq!(fw_reference(m, 0), 1);
        assert_eq!(fw_undo(m), 1);
        assert_eq!(fw_reference(m, 1), 1);
        assert_eq!(bytes(fw_export(m, 3)), edited);
        assert_eq!(fw_redo(m), 1);
        assert_eq!(fw_reference(m, 2), 0);
        fw_free(m);
    }
}

#[test]
fn pose_tools_are_bounded_and_undo_as_one_edit() {
    unsafe {
        let m = fw_new();
        assert_eq!(fw_pose_tool(ptr::null_mut(), 0), -1);
        assert_eq!(fw_pose_tool(m, 2), -1);
        assert_eq!(fw_pose_tool(m, 0), 0);
        assert_eq!(fw_pose_tool(m, 1), 0);
        assert_eq!(fw_set(m, 0, 0, 300), 1);
        let initial = bytes(fw_export(m, 0));
        assert_eq!(fw_set(m, 2, 3, 600), 1);
        let left = bytes(fw_export(m, 0));
        assert_eq!(fw_pose_tool(m, 0), 1);
        assert_eq!(fw_get(m, 2, 4), 600);
        assert_eq!(fw_get(m, 2, 3), 0);
        let right = bytes(fw_export(m, 0));
        assert_eq!(fw_pose_tool(m, 1), 1);
        assert_eq!(bytes(fw_export(m, 0)), initial);
        assert_eq!(fw_undo(m), 1);
        assert_eq!(bytes(fw_export(m, 0)), right);
        assert_eq!(fw_undo(m), 1);
        assert_eq!(bytes(fw_export(m, 0)), left);
        fw_free(m);
    }
}

#[test]
fn face_view_target_reads_displayed_character_without_editing() {
    unsafe {
        assert!(fw_face_view_target(ptr::null()).is_nan());
        let model = fw_new();
        let initial = fw_face_view_target(model);
        assert!((initial - 1.65).abs() < 0.01);
        assert_eq!(fw_reference(model, 0), 0);
        assert_eq!(fw_set(model, 0, 0, 1000), 1);
        let taller = fw_face_view_target(model);
        assert!(taller > initial + 0.1);
        assert_eq!(fw_reference(model, 1), 1);
        assert_eq!(fw_face_view_target(model), initial);
        assert_eq!(fw_get(model, 0, 0), 1000);
        assert_eq!(fw_reference(model, 1), 1);
        assert_eq!(fw_face_view_target(model), taller);
        fw_free(model);
    }
}

#[test]
fn hand_view_target_tracks_working_or_reference_without_editing() {
    unsafe {
        assert!(fw_hand_view_target(ptr::null(), 0).x.is_nan());
        let model = fw_new();
        let project = bytes(fw_export(model, 0));
        let left = fw_hand_view_target(model, 0);
        let right = fw_hand_view_target(model, 1);
        assert!(left.x < -0.35 && right.x > 0.35);
        assert_eq!(left.x, -right.x);
        assert_eq!((left.y, left.z), (right.y, right.z));
        let invalid = fw_hand_view_target(model, 2);
        assert!(invalid.x.is_nan() && invalid.y.is_nan() && invalid.z.is_nan());
        assert_eq!(fw_undo(model), 0);
        assert_eq!(bytes(fw_export(model, 0)), project);
        assert_eq!(fw_reference(model, 0), 0);
        assert_eq!(fw_set(model, 0, 18, 1000), 1);
        assert_eq!(fw_set(model, 2, 3, 650), 1);
        let posed_left = fw_hand_view_target(model, 0);
        assert!((posed_left.z - left.z).abs() > 0.05);
        let extended_right = fw_hand_view_target(model, 1);
        assert!(extended_right.y < right.y - 0.04);
        let working = bytes(fw_export(model, 0));
        assert_eq!(fw_reference(model, 1), 1);
        assert_eq!(fw_hand_view_target(model, 0), left);
        assert_eq!(fw_hand_view_target(model, 1), right);
        assert_eq!(bytes(fw_export(model, 0)), working);
        assert_eq!(fw_reference(model, 1), 1);
        assert_eq!(fw_hand_view_target(model, 0), posed_left);
        assert_eq!(fw_hand_view_target(model, 1), extended_right);
        fw_free(model);
    }
}

#[test]
fn shape_region_metadata_is_bounded_and_shared() {
    for (index, morph) in Morph::ALL.into_iter().enumerate() {
        assert_eq!(fw_morph_region(index as u32), morph.region() as i32);
    }
    assert_eq!(fw_morph_region(u32::MAX), -1);
}

#[test]
fn foot_view_target_tracks_working_or_reference_without_editing() {
    unsafe {
        assert!(fw_foot_view_target(ptr::null(), 0).x.is_nan());
        let model = fw_new();
        let project = bytes(fw_export(model, 0));
        let left = fw_foot_view_target(model, 0);
        let right = fw_foot_view_target(model, 1);
        assert!(left.x < -0.09 && right.x > 0.09);
        assert_eq!(left.x, -right.x);
        assert_eq!((left.y, left.z), (right.y, right.z));
        let invalid = fw_foot_view_target(model, 2);
        assert!(invalid.x.is_nan() && invalid.y.is_nan() && invalid.z.is_nan());
        assert_eq!(fw_undo(model), 0);
        assert_eq!(bytes(fw_export(model, 0)), project);
        assert_eq!(fw_reference(model, 0), 0);
        assert_eq!(fw_set(model, 2, 6, 550), 1);
        let posed = fw_foot_view_target(model, 0);
        assert!((posed.z - left.z).abs() > 0.05);
        assert_eq!(fw_foot_view_target(model, 1), right);
        let working = bytes(fw_export(model, 0));
        assert_eq!(fw_reference(model, 1), 1);
        assert_eq!(fw_foot_view_target(model, 0), left);
        assert_eq!(bytes(fw_export(model, 0)), working);
        assert_eq!(fw_reference(model, 1), 1);
        assert_eq!(fw_foot_view_target(model, 0), posed);
        fw_free(model);
    }
}

#[test]
fn lower_body_target_follows_reference_or_current_without_editing() {
    unsafe {
        assert!(fw_lower_body_view_target(ptr::null()).x.is_nan());
        let model = fw_new();
        let before = fw_lower_body_view_target(model);
        assert!(before.x.abs() < 1e-6 && (before.y - 0.4775).abs() < 1e-6);
        assert_eq!(fw_reference(model, 0), 0);
        assert_eq!(fw_set(model, 2, 6, 450), 1);
        let posed = fw_lower_body_view_target(model);
        assert_ne!(before, posed);
        let working = bytes(fw_export(model, 0));
        assert_eq!(fw_reference(model, 1), 1);
        assert_eq!(fw_lower_body_view_target(model), before);
        assert_eq!(bytes(fw_export(model, 0)), working);
        assert_eq!(fw_reference(model, 1), 1);
        assert_eq!(fw_lower_body_view_target(model), posed);
        fw_free(model);
    }
}

#[test]
fn cage_export_with_selected_index_validates_handles_and_preserves_state() {
    // SAFETY: one thread owns the live model and every returned blob.
    unsafe {
        let m = fw_new();
        assert_eq!(fw_set(m, 0, 5, 500), 1);
        assert_eq!(fw_set(m, 2, 3, 450), 1);
        let project = bytes(fw_export(m, 0));
        let ordinary = bytes(fw_export(m, 1));
        let rigged = bytes(fw_export(m, 2));
        assert!(fw_export_cage(ptr::null(), 5).is_null());
        assert!(fw_export_cage(m, u32::MAX).is_null());
        for (i, field) in Morph::ALL.into_iter().enumerate() {
            assert_eq!(
                bytes(fw_export_cage(m, i as u32)),
                formwright_geometry::body_morph_glb(&Character::decode(&project).unwrap(), field)
                    .unwrap()
            );
        }
        assert_eq!(bytes(fw_export(m, 0)), project);
        assert_eq!(bytes(fw_export(m, 1)), ordinary);
        assert_eq!(bytes(fw_export(m, 2)), rigged);
        assert_eq!(fw_undo(m), 1);
        assert_eq!(fw_get(m, 2, 3), 0);
        fw_free(m);
    }
}

#[test]
fn face_presets_validate_index_and_preserve_body_and_expression() {
    use formwright_engine::FacePreset;
    unsafe {
        let m = fw_new();
        assert_eq!(fw_set(m, 0, 0, 500), 1);
        assert_eq!(fw_set(m, 0, 16, 300), 1);
        let before = bytes(fw_export(m, 0));
        let working = Character::decode(&before).unwrap();
        assert_eq!(fw_face_preset(ptr::null_mut(), 0), -1);
        assert_eq!(fw_face_preset(m, u32::MAX), -1);
        for (index, preset) in FacePreset::ALL.into_iter().enumerate().skip(1) {
            let mut expected = Editor::new(working.clone());
            assert!(expected.apply_face_preset(preset));
            assert_eq!(fw_face_preset(m, index as u32), 1);
            assert_eq!(bytes(fw_export(m, 0)), expected.character().encode());
            assert_eq!(fw_face_preset(m, index as u32), 0);
            assert_eq!(fw_undo(m), 1);
            assert_eq!(bytes(fw_export(m, 0)), before);
        }
        fw_free(m);
    }
}

#[test]
fn pose_presets_validate_index_and_match_shared_atomic_edit() {
    use formwright_engine::PosePreset;
    unsafe {
        let m = fw_new();
        assert_eq!(fw_set(m, 0, 0, 500), 1);
        assert_eq!(fw_set(m, 1, 2, 2), 1);
        let before = bytes(fw_export(m, 0));
        let working = Character::decode(&before).unwrap();
        assert_eq!(fw_pose_preset(ptr::null_mut(), 0), -1);
        assert_eq!(fw_pose_preset(m, u32::MAX), -1);
        assert_eq!(fw_pose_preset(m, 0), 0);
        for preset in PosePreset::ALL.into_iter().skip(1) {
            let mut expected = Editor::new(working.clone());
            assert!(expected.apply_pose_preset(preset));
            assert_eq!(fw_pose_preset(m, preset as u32), 1);
            assert_eq!(bytes(fw_export(m, 0)), expected.character().encode());
            assert_eq!(fw_pose_preset(m, preset as u32), 0);
            assert_eq!(fw_undo(m), 1);
            assert_eq!(bytes(fw_export(m, 0)), before);
        }
        fw_free(m);
    }
}

#[test]
fn read_only_rig_dimensions_reject_invalid_inputs_and_use_working_shape() {
    unsafe {
        assert_eq!(fw_rig_dimension(std::ptr::null(), 0), i32::MIN);
        let m = fw_new();
        let before = bytes(fw_export(m, 0));
        let dimensions = |m| (0..4).map(|i| fw_rig_dimension(m, i)).collect::<Vec<_>>();
        assert_eq!(dimensions(m), [348, 172, 422, 816]);
        assert_eq!(fw_rig_dimension(m, 4), i32::MIN);
        assert_eq!(fw_rig_dimension(m, u32::MAX), i32::MIN);
        assert_eq!(bytes(fw_export(m, 0)), before);
        assert_eq!(fw_reference(m, 0), 0); // default reference already equals working state
        assert_eq!(fw_set(m, 0, 1, 1000), 1);
        assert_eq!(fw_rig_dimension(m, 0), 393);
        assert_eq!(fw_reference(m, 1), 1);
        assert_eq!(fw_rig_dimension(m, 0), 393);
        assert_eq!(fw_undo(m), 1);
        assert_eq!(dimensions(m), [348, 172, 422, 816]);
        fw_free(m);
    }
}

#[test]
fn expression_presets_validate_and_match_shared_atomic_edit() {
    use formwright_engine::ExpressionPreset;
    unsafe {
        let m = fw_new();
        assert_eq!(fw_set(m, 0, 0, 100), 1);
        assert_eq!(fw_set(m, 2, 1, 150), 1);
        let before = bytes(fw_export(m, 0));
        let working = Character::decode(&before).unwrap();
        assert_eq!(fw_expression_preset(ptr::null_mut(), 0), -1);
        assert_eq!(fw_expression_preset(m, u32::MAX), -1);
        assert_eq!(fw_expression_preset(m, 0), 0);
        for preset in ExpressionPreset::ALL.into_iter().skip(1) {
            let mut expected = Editor::new(working.clone());
            assert!(expected.apply_expression_preset(preset));
            assert_eq!(fw_expression_preset(m, preset as u32), 1);
            assert_eq!(bytes(fw_export(m, 0)), expected.character().encode());
            assert_eq!(fw_expression_preset(m, preset as u32), 0);
            assert_eq!(fw_undo(m), 1);
            assert_eq!(bytes(fw_export(m, 0)), before);
        }
        fw_free(m);
    }
}

#[test]
fn body_preset_validates_indices_and_preserves_face_and_expression() {
    use formwright_engine::ProportionPreset;
    unsafe {
        let m = fw_new();
        assert_eq!(fw_set(m, 0, 5, 400), 1);
        assert_eq!(fw_set(m, 0, 16, 300), 1);
        assert_eq!(fw_set(m, 0, 20, 350), 1);
        assert_eq!(fw_set(m, 1, 2, 5), 1);
        assert_eq!(fw_set(m, 2, 3, 400), 1);
        let before = bytes(fw_export(m, 0));
        assert_eq!(fw_body_preset(ptr::null_mut(), 0), -1);
        assert_eq!(fw_body_preset(m, u32::MAX), -1);
        assert_eq!(fw_body_preset(m, 0), 0);
        for (i, preset) in ProportionPreset::ALL.into_iter().enumerate().skip(1) {
            let mut expected = Editor::new(Character::decode(&before).unwrap());
            assert!(expected.apply_body_preset(preset));
            assert_eq!(fw_body_preset(m, i as u32), 1);
            assert_eq!(bytes(fw_export(m, 0)), expected.character().encode());
            assert_eq!(fw_body_preset(m, i as u32), 0);
            assert_eq!(fw_undo(m), 1);
            assert_eq!(bytes(fw_export(m, 0)), before);
            assert_eq!(fw_redo(m), 1);
            assert_eq!(bytes(fw_export(m, 0)), expected.character().encode());
            assert_eq!(fw_undo(m), 1);
        }
        fw_free(m);
    }
}

#[test]
fn pose_region_metadata_is_bounded_and_shared() {
    for (index, joint) in Joint::ALL.into_iter().enumerate() {
        assert_eq!(fw_joint_region(index as u32), joint.region() as i32);
    }
    assert_eq!(fw_joint_region(u32::MAX), -1);
}

#[test]
fn copy_pose_abi_validates_bounds_and_preserves_identity_and_history() {
    // SAFETY: uniquely owned live handles or null, with valid bounded buffers.
    unsafe {
        let source = fw_new();
        let target = fw_new();
        assert_eq!(fw_set(source, 0, 4, -1000), 1);
        assert_eq!(fw_set(source, 1, 0, 1), 1);
        assert_eq!(fw_set(source, 2, 25, 300), 1);
        assert_eq!(fw_set(source, 2, 26, -250), 1);
        let src = bytes(fw_export(source, 0));
        assert_eq!(fw_set(target, 0, 4, 1000), 1);
        assert_eq!(fw_set(target, 1, 0, 4), 1);
        assert_eq!(fw_set(target, 1, 2, 5), 1);
        assert_eq!(fw_set(target, 2, 9, 950), 1);
        let before = bytes(fw_export(target, 0));
        assert_eq!(fw_copy_pose(ptr::null_mut(), src.as_ptr(), src.len()), -1);
        assert_eq!(fw_copy_pose(target, ptr::null(), src.len()), -1);
        assert_eq!(fw_copy_pose(target, src.as_ptr(), 0), -1);
        assert_eq!(fw_copy_pose(target, src.as_ptr(), usize::MAX), -1);
        assert_eq!(fw_copy_pose(target, b"bad".as_ptr(), 3), -1);
        assert_eq!(bytes(fw_export(target, 0)), before);
        assert_eq!(fw_copy_pose(target, src.as_ptr(), src.len()), 1);
        let after = bytes(fw_export(target, 0));
        let mut expected = Editor::new(Character::decode(&before).unwrap());
        assert!(expected.copy_pose(&Character::decode(&src).unwrap()));
        assert_eq!(after, expected.character().encode());
        assert_eq!(fw_copy_pose(target, src.as_ptr(), src.len()), 0);
        assert_eq!(fw_copy_pose(target, b"bad".as_ptr(), 3), -1);
        assert_eq!(fw_undo(target), 1);
        assert_eq!(bytes(fw_export(target, 0)), before);
        assert_eq!(fw_copy_pose(target, before.as_ptr(), before.len()), 0);
        assert_eq!(fw_redo(target), 1);
        assert_eq!(bytes(fw_export(target, 0)), after);
        assert_eq!(bytes(fw_export(source, 0)), src);
        fw_free(source);
        fw_free(target);
    }
}

#[test]
fn copy_shape_abi_validates_region_and_source_and_preserves_other_fields() {
    use formwright_engine::ShapeRegion;
    // SAFETY: unique live models or null, input readable for accepted bounds.
    unsafe {
        let source = fw_new();
        let target = fw_new();
        assert_eq!(fw_set(source, 0, 4, -1000), 1);
        assert_eq!(fw_set(source, 0, 0, -1000), 1);
        assert_eq!(fw_set(source, 0, 20, -1000), 1);
        assert_eq!(fw_set(source, 1, 0, 1), 1);
        assert_eq!(fw_set(source, 2, 26, -250), 1);
        let src = bytes(fw_export(source, 0));
        assert_eq!(fw_set(target, 0, 4, 1000), 1);
        assert_eq!(fw_set(target, 0, 0, 1000), 1);
        assert_eq!(fw_set(target, 0, 16, 100), 1);
        assert_eq!(fw_set(target, 0, 20, 350), 1);
        assert_eq!(fw_set(target, 1, 0, 4), 1);
        assert_eq!(fw_set(target, 1, 2, 5), 1);
        assert_eq!(fw_set(target, 2, 26, 250), 1);
        let before = bytes(fw_export(target, 0));
        assert_eq!(
            fw_copy_shape(ptr::null_mut(), src.as_ptr(), src.len(), 0),
            -1
        );
        assert_eq!(fw_copy_shape(target, ptr::null(), src.len(), 0), -1);
        assert_eq!(fw_copy_shape(target, src.as_ptr(), 0, 0), -1);
        assert_eq!(fw_copy_shape(target, src.as_ptr(), usize::MAX, 0), -1);
        assert_eq!(fw_copy_shape(target, src.as_ptr(), src.len(), 99), -1);
        assert_eq!(fw_copy_shape(target, b"bad".as_ptr(), 3, 1), -1);
        assert_eq!(bytes(fw_export(target, 0)), before);
        let mut expected = Editor::new(Character::decode(&before).unwrap());
        let source_char = Character::decode(&src).unwrap();
        for (kind, region) in [(1, ShapeRegion::Face), (0, ShapeRegion::Body)] {
            assert!(expected.copy_shape(&source_char, region));
            assert_eq!(fw_copy_shape(target, src.as_ptr(), src.len(), kind), 1);
            assert_eq!(bytes(fw_export(target, 0)), expected.character().encode());
            assert_eq!(fw_copy_shape(target, src.as_ptr(), src.len(), kind), 0);
        }
        let after = bytes(fw_export(target, 0));
        assert_eq!(fw_undo(target), 1);
        assert_eq!(fw_undo(target), 1);
        assert_eq!(bytes(fw_export(target, 0)), before);
        assert_eq!(fw_redo(target), 1);
        assert_eq!(fw_redo(target), 1);
        assert_eq!(bytes(fw_export(target, 0)), after);
        assert_eq!(bytes(fw_export(source, 0)), src);
        fw_free(source);
        fw_free(target);
    }
}

#[test]
fn copy_expression_abi_validates_source_and_preserves_other_fields() {
    // SAFETY: unique live models or null, accepted input spans remain readable.
    unsafe {
        let source = fw_new();
        let target = fw_new();
        assert_eq!(fw_set(source, 0, 4, -1000), 1);
        assert_eq!(fw_set(source, 0, 20, 350), 1);
        assert_eq!(fw_set(source, 0, 21, 600), 1);
        let src = bytes(fw_export(source, 0));
        assert_eq!(fw_set(target, 0, 4, 1000), 1);
        assert_eq!(fw_set(target, 0, 16, 450), 1);
        assert_eq!(fw_set(target, 1, 2, 5), 1);
        assert_eq!(fw_set(target, 2, 26, 250), 1);
        let before = bytes(fw_export(target, 0));
        assert_eq!(
            fw_copy_expression(ptr::null_mut(), src.as_ptr(), src.len()),
            -1
        );
        assert_eq!(fw_copy_expression(target, ptr::null(), src.len()), -1);
        assert_eq!(fw_copy_expression(target, src.as_ptr(), 0), -1);
        assert_eq!(fw_copy_expression(target, src.as_ptr(), usize::MAX), -1);
        assert_eq!(fw_copy_expression(target, b"bad".as_ptr(), 3), -1);
        assert_eq!(bytes(fw_export(target, 0)), before);
        let mut expected = Editor::new(Character::decode(&before).unwrap());
        assert!(expected.copy_expression(&Character::decode(&src).unwrap()));
        assert_eq!(fw_copy_expression(target, src.as_ptr(), src.len()), 1);
        let after = bytes(fw_export(target, 0));
        assert_eq!(after, expected.character().encode());
        assert_eq!(fw_copy_expression(target, src.as_ptr(), src.len()), 0);
        assert_eq!(fw_undo(target), 1);
        assert_eq!(bytes(fw_export(target, 0)), before);
        assert_eq!(fw_copy_expression(target, before.as_ptr(), before.len()), 0);
        assert_eq!(fw_redo(target), 1);
        assert_eq!(bytes(fw_export(target, 0)), after);
        assert_eq!(bytes(fw_export(source, 0)), src);
        fw_free(source);
        fw_free(target);
    }
}
