use formwright_engine::{Appearance, Character, Command, Editor, Joint, Morph};
use formwright_web::BrowserModel;
#[test]
fn browser_model_matches_shared_engine_and_roundtrips() {
    let mut model = BrowserModel::new();
    let mut engine = Editor::default();
    for (i, morph) in Morph::ALL.into_iter().enumerate() {
        let value = (i as i32 * 100 - 600).min(1000);
        assert_eq!(
            model.set_morph(i as u32, value),
            engine
                .apply(Command::SetMorph(morph, value as i16))
                .unwrap()
        );
        assert_eq!(model.morph(i as u32), value);
    }
    for (i, kind) in Appearance::ALL.into_iter().enumerate() {
        let value = kind.count() - 1;
        assert!(model.set_appearance(i as u32, value.into()));
        engine.apply(Command::SetAppearance(kind, value)).unwrap();
        assert_eq!(model.appearance(i as u32), i32::from(value));
    }
    let bytes = engine.character().encode();
    assert_eq!(model.snapshot(), bytes);
    let glb = model.glb();
    assert_eq!(
        glb,
        formwright_geometry::character_glb(engine.character()).unwrap()
    );
    assert_eq!(
        model.expression_glb(),
        formwright_geometry::expression_rigged_character_glb(engine.character()).unwrap()
    );
    assert_eq!(model.snapshot(), bytes);
    assert!(model.undo());
    assert_ne!(model.snapshot(), bytes);
    assert!(model.redo());
    assert_eq!(model.snapshot(), bytes);
    let mut new = BrowserModel::new();
    assert!(new.restore(&bytes));
    assert_eq!(new.snapshot(), bytes);
    assert_eq!(new.glb(), glb);
    assert!(!new.undo());
    assert_eq!(
        Character::decode(&new.snapshot()).unwrap(),
        *engine.character()
    );
}
#[test]
fn invalid_and_noop_commands_leave_snapshot_and_history_untouched() {
    let mut m = BrowserModel::new();
    let original = m.snapshot();
    assert_eq!(m.morph(99), i32::MIN);
    assert_eq!(m.appearance(99), i32::MIN);
    for value in [-1001, 1001, i32::MAX, i32::MIN] {
        assert!(!m.set_morph(0, value));
    }
    assert!(!m.set_morph(99, 1));
    assert!(!m.set_morph(0, 0));
    assert!(!m.set_appearance(99, 0));
    for value in [-1, 8, 256, i32::MAX] {
        assert!(!m.set_appearance(0, value));
    }
    assert!(!m.set_appearance(0, 0));
    assert!(!m.restore(&[1, 2, 3]));
    assert_eq!(m.snapshot(), original);
    assert!(!m.undo());
    assert!(!m.redo());
}

#[test]
fn browser_pose_bounds_and_exact_v2_restore() {
    use formwright_engine::Joint;
    let mut m = BrowserModel::new();
    assert_eq!(m.joint(99), i32::MIN);
    assert!(!m.set_joint(99, 0));
    assert!(!m.set_joint(0, i32::MAX));
    assert!(!m.set_joint(0, 451));
    assert!(!m.set_joint(0, 0));
    assert!(m.set_joint(1, 600));
    assert_eq!(m.joint(1), 600);
    let snapshot = m.snapshot();
    assert_eq!(&snapshot[..8], b"FWRIGHT2");
    assert_eq!(
        Character::decode(&snapshot)
            .unwrap()
            .joint(Joint::LeftArmRaise),
        600
    );
    let glb = m.glb();
    assert!(m.undo());
    assert_eq!(m.snapshot().len(), 44);
    assert!(m.redo());
    assert_eq!(m.snapshot(), snapshot);
    let mut other = BrowserModel::new();
    assert!(other.restore(&snapshot));
    assert_eq!(other.glb(), glb);
    assert_eq!(other.rigged_glb(), m.rigged_glb());
    assert_ne!(other.rigged_glb(), glb);
}

#[test]
fn presets_are_one_undoable_shape_edit_and_reject_unknown_indices() {
    let mut model = BrowserModel::new();
    assert!(model.set_appearance(0, 6));
    assert!(model.set_joint(3, 400));
    let before = model.snapshot();
    assert!(!model.preset(4));
    for index in 1..4 {
        assert!(model.preset(index));
        assert!(!model.preset(index));
        assert_eq!(model.appearance(0), 6);
        assert_eq!(model.joint(3), 400);
        let after = model.snapshot();
        assert!(model.undo());
        assert_eq!(model.snapshot(), before);
        assert!(!model.preset(99));
        assert!(model.redo());
        assert_eq!(model.snapshot(), after);
        assert!(model.undo());
    }
}

#[test]
fn reference_preview_does_not_modify_browser_project_or_exports() {
    let mut model = BrowserModel::new();
    assert!(!model.mark_reference());
    assert!(!model.toggle_comparison());
    assert!(model.set_morph(0, 400));
    let after = model.snapshot();
    let glb = model.glb();
    let rigged = model.rigged_glb();
    assert!(model.toggle_comparison());
    assert!(model.is_comparing());
    assert_eq!(model.snapshot(), after);
    assert_eq!(model.glb(), glb);
    assert_eq!(model.rigged_glb(), rigged);
    assert!(model.toggle_comparison());
    assert!(model.mark_reference());
    assert!(!model.is_comparing());
    assert!(model.undo());
    assert!(model.toggle_comparison());
    assert!(model.restore(&after));
    assert!(!model.is_comparing());
    assert!(!model.toggle_comparison());
}

#[test]
fn mirror_and_reset_pose_keep_working_shape_and_one_undo_step() {
    let mut model = BrowserModel::new();
    assert!(!model.mirror_pose());
    assert!(!model.reset_pose());
    assert!(model.set_morph(0, 750));
    let unposed = model.snapshot();
    assert!(model.set_joint(3, 800));
    let left = model.snapshot();
    assert!(model.mirror_pose());
    assert_eq!(model.joint(3), 0);
    assert_eq!(model.joint(4), 800);
    assert_eq!(model.morph(0), 750);
    let right = model.snapshot();
    assert!(model.reset_pose());
    assert_eq!(model.snapshot(), unposed);
    assert!(model.undo());
    assert_eq!(model.snapshot(), right);
    assert!(model.undo());
    assert_eq!(model.snapshot(), left);
}

#[test]
fn region_metadata_matches_every_engine_morph_without_editing() {
    let model = BrowserModel::new();
    let before = model.snapshot();
    for (index, morph) in Morph::ALL.into_iter().enumerate() {
        assert_eq!(model.morph_region(index as u32), morph.region() as i32);
    }
    assert_eq!(model.morph_region(99), -1);
    assert_eq!(model.snapshot(), before);
}

#[test]
fn browser_file_limit_tracks_shared_canonical_format() {
    let model = BrowserModel::new();
    assert_eq!(
        model.project_max_bytes() as usize,
        formwright_engine::PROJECT_BYTES
    );
}

#[test]
fn selected_cage_export_is_bounded_and_preserves_working_shape() {
    let mut model = BrowserModel::new();
    assert!(model.set_morph(5, 500));
    assert!(model.set_joint(3, 400));
    assert!(model.toggle_comparison());
    let before = model.snapshot();
    let ordinary = model.glb();
    let rigged = model.rigged_glb();
    for (index, field) in Morph::ALL.into_iter().enumerate() {
        assert_eq!(
            model.cage_morph_glb(index as u32),
            formwright_geometry::body_morph_glb(&Character::decode(&before).unwrap(), field)
                .unwrap()
        );
    }
    assert!(model.cage_morph_glb(u32::MAX).is_empty());
    assert_eq!(model.snapshot(), before);
    assert_eq!(model.glb(), ordinary);
    assert_eq!(model.rigged_glb(), rigged);
    assert!(model.is_comparing());
    assert!(model.undo());
    assert_eq!(model.joint(3), 0);
}

#[test]
fn face_presets_are_shared_atomic_edits_and_invalid_indices_are_safe() {
    use formwright_engine::FacePreset;
    let mut model = BrowserModel::new();
    assert!(model.set_morph(0, 500));
    assert!(model.set_morph(16, 300));
    let before = model.snapshot();
    let initial = Character::decode(&before).unwrap();
    for (index, preset) in FacePreset::ALL.into_iter().enumerate().skip(1) {
        let mut expected = Editor::new(initial.clone());
        assert!(expected.apply_face_preset(preset));
        assert!(model.face_preset(index as u32));
        assert_eq!(model.snapshot(), expected.character().encode());
        assert!(!model.face_preset(index as u32));
        assert!(!model.face_preset(99));
        assert!(model.undo());
        assert_eq!(model.snapshot(), before);
        assert!(model.redo());
        assert_eq!(model.snapshot(), expected.character().encode());
        assert!(model.undo());
    }
}

#[test]
fn pose_presets_are_shared_atomic_edits_and_reject_invalid_indices() {
    use formwright_engine::{Appearance, Command, Editor, Morph, PosePreset};
    let mut model = BrowserModel::new();
    assert!(model.set_morph(Morph::Height as u32, 250));
    assert!(model.set_appearance(Appearance::Hair as u32, 2));
    let mut expected = Editor::default();
    expected
        .apply(Command::SetMorph(Morph::Height, 250))
        .unwrap();
    expected
        .apply(Command::SetAppearance(Appearance::Hair, 2))
        .unwrap();
    assert!(!model.pose_preset(99));
    assert!(!model.pose_preset(0));
    for preset in PosePreset::ALL.into_iter().skip(1) {
        let previous = model.snapshot();
        assert!(expected.apply_pose_preset(preset));
        assert!(model.pose_preset(preset as u32));
        let snapshot = model.snapshot();
        assert_eq!(snapshot, expected.character().encode());
        assert!(!model.pose_preset(preset as u32));
        assert!(!model.pose_preset(u32::MAX));
        assert!(model.undo());
        assert_eq!(model.snapshot(), previous);
        assert!(!model.pose_preset(99));
        assert!(model.redo());
        assert_eq!(model.snapshot(), snapshot);
    }
}

#[test]
fn rig_dimensions_are_read_only_and_follow_working_not_reference_character() {
    let mut m = BrowserModel::new();
    let original = m.snapshot();
    let neutral = m.rig_dimensions();
    assert_eq!(neutral, &[348, 172, 422, 816]);
    assert_eq!(m.snapshot(), original);
    m.mark_reference();
    assert!(m.set_morph(1, 1000));
    let edited = m.rig_dimensions();
    assert!(edited[0] > neutral[0]);
    assert!(m.toggle_comparison());
    assert_eq!(m.rig_dimensions(), edited);
    assert!(m.undo());
    assert_eq!(m.rig_dimensions(), neutral);
}

#[test]
fn expression_preset_matches_shared_model_and_invalid_is_noop() {
    use formwright_engine::{Command, Editor, ExpressionPreset, Morph};
    let mut model = BrowserModel::new();
    let mut expected = Editor::default();
    assert!(model.set_morph(0, 400));
    expected
        .apply(Command::SetMorph(Morph::Height, 400))
        .unwrap();
    for (i, preset) in ExpressionPreset::ALL.into_iter().enumerate() {
        assert_eq!(
            model.expression_preset(i as u32),
            expected.apply_expression_preset(preset)
        );
        assert_eq!(model.snapshot(), expected.character().encode());
        let saved = model.snapshot();
        assert!(!model.expression_preset(99));
        assert_eq!(model.snapshot(), saved);
    }
}

#[test]
fn body_preset_is_selective_atomic_and_rejects_invalid_indices() {
    use formwright_engine::ProportionPreset;
    let mut model = BrowserModel::new();
    assert!(model.set_morph(5, 400));
    assert!(model.set_morph(16, 300));
    assert!(model.set_morph(20, 350));
    assert!(model.set_appearance(2, 5));
    assert!(model.set_joint(3, 400));
    let before = model.snapshot();
    assert!(!model.body_preset(0));
    assert!(!model.body_preset(u32::MAX));
    for (i, preset) in ProportionPreset::ALL.into_iter().enumerate().skip(1) {
        let mut expected = Editor::new(Character::decode(&before).unwrap());
        assert!(expected.apply_body_preset(preset));
        assert!(model.body_preset(i as u32));
        assert_eq!(model.snapshot(), expected.character().encode());
        assert!(!model.body_preset(i as u32));
        assert!(model.undo());
        assert_eq!(model.snapshot(), before);
        assert!(model.redo());
        assert_eq!(model.snapshot(), expected.character().encode());
        assert!(model.undo());
    }
}

#[test]
fn pose_region_metadata_is_bounded_and_read_only() {
    let model = BrowserModel::new();
    let original = model.snapshot();
    for (index, joint) in Joint::ALL.into_iter().enumerate() {
        assert_eq!(model.joint_region(index as u32), joint.region() as i32);
    }
    assert_eq!(model.joint_region(u32::MAX), -1);
    assert_eq!(model.snapshot(), original);
}

#[test]
fn browser_copy_pose_rejects_corruption_and_keeps_identity_and_history() {
    let mut source = BrowserModel::new();
    assert!(source.set_morph(Morph::HeadWidth as u32, -500));
    assert!(source.set_appearance(Appearance::Skin as u32, 1));
    assert!(source.set_joint(Joint::HeadPitch as u32, 300));
    assert!(source.set_joint(Joint::HeadRoll as u32, -250));
    let bytes = source.snapshot();
    let mut target = BrowserModel::new();
    assert!(target.set_morph(Morph::HeadWidth as u32, 700));
    assert!(target.set_appearance(Appearance::Hair as u32, 5));
    assert!(target.set_joint(Joint::RightKneeBend as u32, 450));
    let before = target.snapshot();
    assert_eq!(target.copy_pose(&bytes), 1);
    let after = target.snapshot();
    let mut expected = Editor::new(Character::decode(&before).unwrap());
    assert!(expected.copy_pose(&Character::decode(&bytes).unwrap()));
    assert_eq!(after, expected.character().encode());
    assert_eq!(target.copy_pose(&bytes), 0);
    assert_eq!(target.copy_pose(b"bad"), -1);
    assert_eq!(target.snapshot(), after);
    assert!(target.undo());
    assert_eq!(target.snapshot(), before);
    assert_eq!(target.copy_pose(&before), 0);
    assert!(target.redo());
    assert_eq!(target.snapshot(), after);
    assert_eq!(source.snapshot(), bytes);
}

#[test]
fn browser_shape_transfer_is_selective_bounded_and_undoable() {
    use formwright_engine::ShapeRegion;
    let mut source = BrowserModel::new();
    assert!(source.set_morph(Morph::HeadWidth as u32, -500));
    assert!(source.set_morph(Morph::Height as u32, -300));
    assert!(source.set_morph(Morph::JawOpening as u32, -500));
    assert!(source.set_appearance(Appearance::Skin as u32, 1));
    let bytes = source.snapshot();
    let mut target = BrowserModel::new();
    assert!(target.set_morph(Morph::HeadWidth as u32, 700));
    assert!(target.set_morph(Morph::Height as u32, 400));
    assert!(target.set_morph(Morph::JawOpening as u32, 350));
    assert!(target.set_joint(Joint::HeadRoll as u32, 250));
    assert!(target.set_appearance(Appearance::Hair as u32, 5));
    let initial = target.snapshot();
    assert_eq!(target.copy_shape(&bytes, 99), -1);
    assert_eq!(target.copy_shape(b"bad", 0), -1);
    assert_eq!(target.snapshot(), initial);
    let mut expected = Editor::new(Character::decode(&initial).unwrap());
    let source_char = Character::decode(&bytes).unwrap();
    for (kind, region) in [(1, ShapeRegion::Face), (0, ShapeRegion::Body)] {
        assert!(expected.copy_shape(&source_char, region));
        assert_eq!(target.copy_shape(&bytes, kind), 1);
        assert_eq!(target.snapshot(), expected.character().encode());
        assert_eq!(target.copy_shape(&bytes, kind), 0);
    }
    let after = target.snapshot();
    assert!(target.undo());
    assert!(target.redo());
    assert_eq!(target.snapshot(), after);
    assert_eq!(source.snapshot(), bytes);
}

#[test]
fn browser_expression_transfer_is_selective_bounded_and_undoable() {
    let mut source = BrowserModel::new();
    assert!(source.set_morph(Morph::HeadWidth as u32, -500));
    assert!(source.set_morph(Morph::JawOpening as u32, 350));
    assert!(source.set_morph(Morph::LidClosure as u32, 600));
    let bytes = source.snapshot();
    let mut target = BrowserModel::new();
    assert!(target.set_morph(Morph::HeadWidth as u32, 700));
    assert!(target.set_morph(Morph::Smile as u32, 450));
    assert!(target.set_joint(Joint::HeadRoll as u32, 250));
    assert!(target.set_appearance(Appearance::Hair as u32, 5));
    let initial = target.snapshot();
    assert_eq!(target.copy_expression(b"bad"), -1);
    assert_eq!(target.snapshot(), initial);
    let mut expected = Editor::new(Character::decode(&initial).unwrap());
    assert!(expected.copy_expression(&Character::decode(&bytes).unwrap()));
    assert_eq!(target.copy_expression(&bytes), 1);
    let after = target.snapshot();
    assert_eq!(after, expected.character().encode());
    assert_eq!(target.copy_expression(&bytes), 0);
    assert!(target.undo());
    assert_eq!(target.snapshot(), initial);
    assert_eq!(target.copy_expression(&initial), 0);
    assert!(target.redo());
    assert_eq!(target.snapshot(), after);
    assert_eq!(source.snapshot(), bytes);
}
