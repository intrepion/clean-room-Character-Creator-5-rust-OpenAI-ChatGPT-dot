use formwright_desktop::{Action, Change, Session};
use formwright_engine::{Appearance, Joint, Morph};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "formwright-desktop-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
#[test]
fn edits_and_camera_have_separate_invalidation() {
    let mut s = Session::new();
    assert!(!s.dirty());
    assert!(!s.apply(Action::Undo).geometry);
    assert!(!s.apply(Action::Orbit(0., 0.)).redraw);
    assert!(s.apply(Action::Orbit(0.2, 0.3)).redraw);
    assert!(!s.dirty());
    assert!(!s.apply(Action::Orbit(f32::NAN, 0.)).redraw);
    assert!(s.apply(Action::Zoom(-100.)).redraw);
    assert_eq!(s.camera().distance, 0.18);
    assert!(!s.apply(Action::Zoom(-1.)).redraw);
    assert!(s.apply(Action::Adjust(Morph::Height, 2000)).geometry);
    assert_eq!(s.character().morph(Morph::Height), 1000);
    assert!(s.dirty());
    assert!(!s.apply(Action::Adjust(Morph::Height, 100)).geometry);
    assert!(s.apply(Action::Undo).geometry);
    assert!(!s.dirty());
    assert!(s.apply(Action::Redo).geometry);
    assert!(s.apply(Action::Cycle(Appearance::Eyes)).geometry);
    assert_eq!(s.character().appearance(Appearance::Eyes), 1);
    for _ in 1..6 {
        s.apply(Action::Cycle(Appearance::Eyes));
    }
    assert_eq!(s.character().appearance(Appearance::Eyes), 0);
}
#[test]
fn save_reopen_conflict_and_export_never_overwrite() {
    let dir = Temp::new();
    let project = dir.0.join("test.formwright");
    let glb = dir.0.join("test.glb");
    let mut s = Session::new();
    assert!(s.reload(&project).is_err());
    s.apply(Action::Adjust(Morph::NoseWidth, -100));
    assert!(s.dirty());
    s.save(&project).unwrap();
    assert!(!s.dirty());
    let mut other = Session::new();
    other.reload(&project).unwrap();
    assert_eq!(s.character(), other.character());
    other.apply(Action::Adjust(Morph::Height, 500));
    other.save(&project).unwrap();
    s.apply(Action::Cycle(Appearance::Skin));
    assert!(s.save(&project).is_err());
    assert!(s.dirty());
    assert_eq!(
        formwright_storage::load(&project).unwrap(),
        *other.character()
    );
    s.export(&glb).unwrap();
    let exported = fs::read(&glb).unwrap();
    assert_eq!(&exported[..4], b"glTF");
    assert!(s.export(&glb).is_err());
    assert_eq!(fs::read(&glb).unwrap(), exported);
    s.reload(&project).unwrap();
    assert!(!s.dirty());
    assert_eq!(s.character(), other.character());
    assert!(!s.apply(Action::Undo).geometry);
}

#[test]
fn camera_bounds_and_failed_operations_preserve_edit() {
    let mut s = Session::default();
    assert!(!s.apply(Action::Orbit(0., f32::INFINITY)).redraw);
    assert!(s.apply(Action::Orbit(-0.5, 9.)).redraw);
    assert_eq!(s.camera().pitch, 1.45);
    assert!(s.apply(Action::Orbit(0., -9.)).redraw);
    assert_eq!(s.camera().pitch, -1.45);
    assert!(!s.apply(Action::Zoom(f32::NAN)).redraw);
    assert!(s.apply(Action::Zoom(99.)).redraw);
    assert_eq!(s.camera().distance, 8.);
    assert!(s.apply(Action::Adjust(Morph::Height, -3000)).geometry);
    assert_eq!(s.character().morph(Morph::Height), -1000);
    let dir = Temp::new();
    let first = dir.0.join("first.formwright");
    let second = dir.0.join("second.formwright");
    s.save(&first).unwrap();
    s.save(&second).unwrap();
    s.apply(Action::Cycle(Appearance::Eyes));
    assert!(s.reload(&dir.0.join("missing")).is_err());
    assert_eq!(s.character().appearance(Appearance::Eyes), 1);
    assert!(s.export(&dir.0.join("missing/model.glb")).is_err());
    assert!(s.save(&first).is_err());
    assert!(s.dirty());
}
#[test]
fn posed_session_invalidates_geometry_and_preserves_exact_v2_export() {
    use formwright_engine::Joint;
    let dir = Temp::new();
    let path = dir.0.join("pose.formwright");
    let glb = dir.0.join("pose.glb");
    let mut s = Session::default();
    assert!(
        !s.apply(Action::AdjustJoint(Joint::LeftArmRaise, -150))
            .geometry
    );
    assert!(
        s.apply(Action::AdjustJoint(Joint::LeftArmRaise, 1000))
            .geometry
    );
    assert_eq!(s.character().joint(Joint::LeftArmRaise), 750);
    assert!(
        !s.apply(Action::AdjustJoint(Joint::LeftArmRaise, 150))
            .geometry
    );
    s.save(&path).unwrap();
    s.export(&glb).unwrap();
    let bytes = fs::read(&glb).unwrap();
    let mut reopened = Session::default();
    reopened.reload(&path).unwrap();
    let glb2 = dir.0.join("reopened.glb");
    reopened.export(&glb2).unwrap();
    assert_eq!(fs::read(glb2).unwrap(), bytes);
    let rigged = dir.0.join("posed.rigged.glb");
    reopened.export_rigged(&rigged).unwrap();
    let expected = fs::read(&rigged).unwrap();
    assert!(!expected.is_empty());
    assert!(reopened.export_rigged(&rigged).is_err());
    let expression = rigged.with_extension("expression.glb");
    reopened.export_expression(&expression).unwrap();
    let original = std::fs::read(&expression).unwrap();
    assert!(reopened.export_expression(&expression).is_err());
    assert_eq!(std::fs::read(&expression).unwrap(), original);

    assert_eq!(fs::read(&rigged).unwrap(), expected);
    assert_eq!(reopened.character(), s.character());
    assert!(
        reopened
            .apply(Action::AdjustJoint(Joint::LeftArmRaise, -750))
            .geometry
    );
    assert_eq!(reopened.character().encode().len(), 44);
}

#[test]
fn preset_invalidates_once_and_undo_restores_exactly() {
    use formwright_engine::{Joint, ProportionPreset};
    let mut s = Session::new();
    assert!(s.apply(Action::Cycle(Appearance::Skin)).geometry);
    assert!(
        s.apply(Action::AdjustJoint(Joint::LeftElbowBend, 400))
            .geometry
    );
    let before = s.character().clone();
    let camera = s.camera();
    assert!(s.apply(Action::Preset(ProportionPreset::Broad)).geometry);
    assert!(!s.apply(Action::Preset(ProportionPreset::Broad)).redraw);
    assert_eq!(s.character().appearance(Appearance::Skin), 1);
    assert_eq!(s.character().joint(Joint::LeftElbowBend), 400);
    assert_eq!(
        (s.camera().yaw, s.camera().pitch, s.camera().distance),
        (camera.yaw, camera.pitch, camera.distance)
    );
    assert!(s.apply(Action::Undo).geometry);
    assert_eq!(s.character(), &before);
}

#[test]
fn comparing_is_session_only_and_save_uses_working_shape() {
    let mut s = Session::new();
    assert!(!s.apply(Action::MarkReference).redraw);
    assert!(!s.apply(Action::ToggleComparison).redraw);
    let before = s.character().clone();
    assert!(s.apply(Action::Adjust(Morph::Height, 200)).geometry);
    let working = s.character().clone();
    assert!(s.apply(Action::ToggleComparison).geometry);
    assert_eq!(s.display_character(), &before);
    assert_eq!(s.character(), &working);
    assert!(s.dirty());
    let t = Temp::new();
    let path = t.0.join("comparison.formwright");
    s.save(&path).unwrap();
    assert_eq!(formwright_storage::load(&path).unwrap(), working);
    assert!(!s.dirty());
    assert!(s.is_comparing());
    assert!(s.apply(Action::MarkReference).geometry);
    assert!(!s.is_comparing());
    assert!(s.apply(Action::Adjust(Morph::Height, 100)).geometry);
    assert!(s.apply(Action::ToggleComparison).geometry);
    assert_eq!(s.display_character(), &working);
    assert!(s.apply(Action::Undo).geometry);
    assert!(!s.is_comparing());
    assert!(s.apply(Action::Redo).geometry);
    assert!(s.apply(Action::MarkReference).redraw);
}

#[test]
fn pose_tools_invalidate_geometry_and_preserve_style() {
    use formwright_engine::Joint;
    let mut s = Session::new();
    assert!(!s.apply(Action::MirrorPose).geometry);
    assert!(!s.apply(Action::ResetPose).geometry);
    s.apply(Action::Adjust(Morph::Height, 300));
    let initial = s.character().clone();
    s.apply(Action::AdjustJoint(Joint::LeftElbowBend, 600));
    let posed = s.character().clone();
    assert!(s.apply(Action::MirrorPose).geometry);
    assert_eq!(s.character().joint(Joint::LeftElbowBend), 0);
    assert_eq!(s.character().joint(Joint::RightElbowBend), 600);
    let mirrored = s.character().clone();
    assert!(s.apply(Action::ResetPose).geometry);
    assert_eq!(s.character(), &initial);
    assert!(s.apply(Action::Undo).geometry);
    assert_eq!(s.character(), &mirrored);
    assert!(s.apply(Action::Undo).geometry);
    assert_eq!(s.character(), &posed);
}

#[test]
fn face_and_body_framing_only_move_camera_and_follow_display_character() {
    let mut s = Session::new();
    let original = s.character().encode();
    let initial = s.camera();
    assert!(!s.apply(Action::FrameFace(false)).redraw);
    let change = s.apply(Action::FrameFace(true));
    assert!(change.redraw && !change.geometry && s.face_view());
    let face = s.camera();
    assert_eq!(face.distance, 0.95);
    assert!(face.target_y > 1.6);
    assert_eq!(s.character().encode(), original);
    assert!(!s.dirty() && !s.apply(Action::Undo).geometry);
    assert!(!s.apply(Action::FrameFace(true)).redraw);
    s.apply(Action::MarkReference);
    s.apply(Action::Adjust(Morph::Height, 1000));
    let taller = s.camera();
    assert!(taller.target_y > face.target_y + 0.1);
    s.apply(Action::ToggleComparison);
    assert_eq!(s.camera(), face);
    let change = s.apply(Action::FrameFace(false));
    assert!(change.redraw && !change.geometry && !s.face_view());
    assert_eq!(s.camera(), initial);
    assert!(s.is_comparing() && s.dirty());
}

#[test]
fn hair_color_is_independent_and_undoable() {
    let mut s = Session::new();
    let before = s.character().encode();
    assert!(s.apply(Action::Cycle(Appearance::HairColor)).geometry);
    let color = s.character().encode();
    assert_eq!(color.len(), 93);
    assert_eq!(s.character().appearance(Appearance::Hair), 0);
    assert!(s.apply(Action::Cycle(Appearance::Hair)).geometry);
    assert_eq!(s.character().appearance(Appearance::HairColor), 1);
    assert!(s.apply(Action::Undo).geometry);
    assert_eq!(s.character().encode(), color);
    assert!(s.apply(Action::Undo).geometry);
    assert_eq!(s.character().encode(), before);
}

#[test]
fn individual_shape_reset_is_one_undoable_edit_and_noop_preserves_redo() {
    let mut state = Session::new();
    state.apply(Action::Adjust(Morph::Height, 350));
    state.apply(Action::Cycle(Appearance::HairColor));
    state.apply(Action::Adjust(Morph::LipFullness, 700));
    let edited = state.character().encode();
    let change = state.apply(Action::ResetMorph(Morph::LipFullness));
    assert!(change.redraw && change.geometry);
    assert_eq!(state.character().morph(Morph::LipFullness), 0);
    assert_eq!(state.character().morph(Morph::Height), 350);
    assert_eq!(state.character().appearance(Appearance::HairColor), 1);
    assert!(state.apply(Action::Undo).geometry);
    assert_eq!(state.character().encode(), edited);
    assert_eq!(
        state.apply(Action::ResetMorph(Morph::Smile)),
        Change::default()
    );
    assert!(state.apply(Action::Redo).geometry);
    assert_eq!(state.character().morph(Morph::LipFullness), 0);
}

#[test]
fn hand_views_follow_pose_and_reference_without_editing_geometry() {
    use formwright_engine::Joint;
    let mut s = Session::new();
    let original = s.character().encode();
    let body = s.camera();
    let change = s.apply(Action::FrameHand(true));
    assert!(change.redraw && !change.geometry);
    let left = s.camera();
    assert!(left.target_x < -0.3 && left.distance < 0.8);
    assert!(!s.apply(Action::FrameHand(true)).redraw);
    let right = {
        s.apply(Action::FrameHand(false));
        s.camera()
    };
    assert_eq!(left.target_x, -right.target_x);
    assert_eq!(left.target_y, right.target_y);
    assert_eq!(s.character().encode(), original);
    assert!(!s.dirty() && !s.apply(Action::Undo).geometry);
    s.apply(Action::FrameHand(true));
    s.apply(Action::MarkReference);
    s.apply(Action::Adjust(Morph::ArmLength, 1000));
    assert!(s.camera().target_y < left.target_y - 0.04);
    s.apply(Action::AdjustJoint(Joint::LeftElbowBend, 650));
    assert!((s.camera().target_z - left.target_z).abs() > 0.05);
    s.apply(Action::ToggleComparison);
    assert_eq!(s.camera(), left);
    s.apply(Action::FrameFace(false));
    assert_eq!(s.camera(), body);
}

#[test]
fn foot_views_follow_pose_and_reference_without_editing_character() {
    use formwright_engine::Joint;
    let mut s = Session::new();
    let original = s.character().encode();
    let body = s.camera();
    let change = s.apply(Action::FrameFoot(true));
    assert!(change.redraw && !change.geometry);
    let left = s.camera();
    assert!(left.target_x < -0.09 && left.target_y < 0.08);
    assert!(!s.apply(Action::FrameFoot(true)).redraw);
    assert!(s.apply(Action::FrameFoot(false)).redraw);
    assert_eq!(left.target_x, -s.camera().target_x);
    assert_eq!(s.character().encode(), original);
    assert!(!s.dirty() && !s.apply(Action::Undo).geometry);
    s.apply(Action::FrameFoot(true));
    s.apply(Action::MarkReference);
    s.apply(Action::AdjustJoint(Joint::LeftHipFlex, 500));
    assert!((s.camera().target_z - left.target_z).abs() > 0.05);
    s.apply(Action::ToggleComparison);
    assert_eq!(s.camera(), left);
    s.apply(Action::FrameFace(false));
    assert_eq!(s.camera(), body);
}

#[test]
fn orthographic_mode_is_camera_only_and_survives_framing() {
    let mut s = Session::new();
    let initial = s.character().encode();
    let front = s.camera();
    assert!(!front.orthographic);
    let change = s.apply(Action::ToggleProjection);
    assert!(change.redraw && !change.geometry);
    assert!(s.camera().orthographic);
    assert_eq!(s.camera().distance, front.distance);
    assert_eq!(s.camera().yaw, front.yaw);
    assert!(!s.dirty() && !s.apply(Action::Undo).geometry);
    assert_eq!(s.character().encode(), initial);
    s.apply(Action::FrameFace(true));
    assert!(s.camera().orthographic);
    s.apply(Action::FrameFoot(true));
    assert!(s.camera().orthographic);
    s.apply(Action::FrameFace(false));
    assert!(s.camera().orthographic);
    s.apply(Action::ToggleProjection);
    assert_eq!(s.camera(), front);
}

#[test]
fn prepare_reload_refuses_dirty_state_preserves_view_and_never_mutates_original() {
    let tmp = Temp::new();
    let path = tmp.0.join("reload.formwright");
    let mut session = Session::new();
    session.save(&path).unwrap();
    session.apply(Action::Orbit(0.4, 0.2));
    session.apply(Action::ToggleProjection);
    session.apply(Action::FrameFace(true));
    let mut external = Session::new();
    external.reload(&path).unwrap();
    external.apply(Action::Adjust(Morph::Height, 200));
    external.save(&path).unwrap();
    session.apply(Action::Adjust(Morph::NoseWidth, 100));
    assert!(session.prepare_reload(&path).unwrap().is_none());
    assert_eq!(session.character().morph(Morph::NoseWidth), 100);
    assert!(session.dirty());
    assert!(session.apply(Action::Undo).geometry);
    assert!(!session.dirty());
    let camera = session.camera();
    let mut prepared = session.prepare_reload(&path).unwrap().unwrap();
    assert_eq!(session.character().morph(Morph::Height), 0);
    assert_eq!(prepared.character().morph(Morph::Height), 200);
    assert!(!prepared.dirty());
    assert_eq!(prepared.inspection(), session.inspection());
    assert_eq!(prepared.orthographic(), session.orthographic());
    assert_eq!(prepared.camera().yaw, camera.yaw);
    assert_eq!(prepared.camera().pitch, camera.pitch);
    assert!(!prepared.apply(Action::Undo).geometry);
    assert!(!prepared.apply(Action::Redo).geometry);
    assert!(!prepared.is_comparing());
    prepared.apply(Action::Adjust(Morph::JawWidth, 100));
    prepared.save(&path).unwrap();
    assert_eq!(
        formwright_storage::load(&path).unwrap(),
        *prepared.character()
    );
    assert!(session.prepare_reload(&tmp.0.join("missing")).is_err());
    fs::write(tmp.0.join("invalid.formwright"), b"bad").unwrap();
    assert!(
        session
            .prepare_reload(&tmp.0.join("invalid.formwright"))
            .is_err()
    );
    assert_eq!(session.character().morph(Morph::Height), 0);
    // Preparing a replacement must not erase the original session's redo.
    assert!(session.apply(Action::Redo).geometry);
    assert_eq!(session.character().morph(Morph::NoseWidth), 100);
}

#[test]
fn recovery_copy_never_overwrites_or_changes_working_session() {
    let tmp = Temp::new();
    let path = tmp.0.join("working.formwright");
    let mut session = Session::new();
    session.save(&path).unwrap();
    let original = fs::read(&path).unwrap();
    let mut other = Session::new();
    other.reload(&path).unwrap();
    other.apply(Action::Adjust(Morph::Height, 200));
    other.save(&path).unwrap();
    let external = fs::read(&path).unwrap();
    assert_ne!(external, original);
    session.apply(Action::Adjust(Morph::Height, 300));
    assert!(session.save(&path).is_err());
    let first = tmp.0.join("working.recovery-1.formwright");
    fs::write(&first, b"existing invalid copy").unwrap();
    let second = tmp.0.join("working.recovery-2.formwright");
    fs::write(second.with_extension("formwright.lock"), b"lock").unwrap();
    let third = tmp.0.join("working.recovery-3.formwright");
    formwright_storage::save(&third, None, other.character()).unwrap();
    let third_bytes = fs::read(&third).unwrap();
    let copy = session.save_recovery_copy(&path).unwrap();
    assert_eq!(copy, tmp.0.join("working.recovery-4.formwright"));
    assert_eq!(fs::read(&third).unwrap(), third_bytes);
    assert_eq!(
        formwright_storage::load(&copy).unwrap(),
        *session.character()
    );
    assert_eq!(fs::read(&path).unwrap(), external);
    assert_eq!(fs::read(&first).unwrap(), b"existing invalid copy");
    assert_eq!(
        fs::read(second.with_extension("formwright.lock")).unwrap(),
        b"lock"
    );
    assert!(session.dirty());
    assert!(session.prepare_reload(&path).unwrap().is_none());
    assert!(session.save(&path).is_err());
    assert!(
        session
            .save_recovery_copy(&tmp.0.join("missing/file.formwright"))
            .is_err()
    );
    assert!(session.apply(Action::Undo).geometry);
    assert!(!session.dirty());
    let reloaded = session.prepare_reload(&path).unwrap().unwrap();
    assert_eq!(reloaded.character().morph(Morph::Height), 200);
}

#[test]
fn recovery_copy_has_a_bounded_collision_search() {
    let tmp = Temp::new();
    let path = tmp.0.join("working.formwright");
    for n in 1..=100 {
        fs::write(
            tmp.0.join(format!("working.recovery-{n}.formwright")),
            b"existing",
        )
        .unwrap();
    }
    let mut session = Session::new();
    session.apply(Action::Adjust(Morph::Height, 100));
    assert!(matches!(
        session.save_recovery_copy(&path),
        Err(formwright_storage::Error::Conflict)
    ));
    assert!(session.dirty());
    assert!(matches!(
        session.save_recovery_copy(std::path::Path::new("")),
        Err(formwright_storage::Error::InvalidFile)
    ));
    assert!(!path.exists());
    for n in 1..=100 {
        assert_eq!(
            fs::read(tmp.0.join(format!("working.recovery-{n}.formwright"))).unwrap(),
            b"existing"
        );
    }
}

#[test]
fn exact_camera_views_cycle_without_model_changes() {
    use formwright_desktop::ViewAngle;
    let mut s = Session::new();
    let initial = s.character().encode();
    s.apply(Action::FrameFace(true));
    s.apply(Action::ToggleProjection);
    s.apply(Action::Zoom(-0.25));
    let front = s.camera();
    assert_eq!(s.view_angle(), Some(ViewAngle::Front));
    for (angle, yaw) in [
        (ViewAngle::Left, std::f32::consts::FRAC_PI_2),
        (ViewAngle::Back, std::f32::consts::PI),
        (ViewAngle::Right, 3. * std::f32::consts::FRAC_PI_2),
        (ViewAngle::Front, 0.),
    ] {
        let change = s.apply(Action::CycleAngle);
        assert!(change.redraw && !change.geometry);
        assert_eq!(s.view_angle(), Some(angle));
        assert_eq!(s.camera().yaw, yaw);
        assert_eq!(s.camera().pitch, 0.);
        assert_eq!(s.camera().distance, front.distance);
        assert_eq!(s.camera().target_y, front.target_y);
        assert!(s.orthographic());
    }
    s.apply(Action::Orbit(0.15, 0.2));
    assert_eq!(s.view_angle(), None);
    s.apply(Action::CycleAngle);
    assert_eq!(s.camera(), front);
    assert!(!s.dirty() && !s.apply(Action::Undo).geometry);
    assert_eq!(s.character().encode(), initial);
    s.apply(Action::CycleAngle);
    s.apply(Action::FrameFace(false));
    assert_eq!(s.view_angle(), Some(ViewAngle::Front));
}

#[test]
fn lower_body_view_preserves_project_and_uses_display_pose() {
    use formwright_render::Inspection;
    let mut s = Session::new();
    let original = s.character().encode();
    let change = s.apply(Action::FrameLowerBody);
    assert!(change.redraw && !change.geometry);
    assert_eq!(s.inspection(), Inspection::LowerBody);
    let camera = s.camera();
    assert_eq!(camera.distance, 1.9);
    assert_eq!(
        [camera.target_x, camera.target_y, camera.target_z],
        formwright_geometry::lower_body_view_target(s.display_character())
    );
    assert_eq!(s.character().encode(), original);
    assert!(!s.dirty());
    s.apply(Action::MarkReference);
    s.apply(Action::AdjustJoint(
        formwright_engine::Joint::LeftHipFlex,
        450,
    ));
    assert_ne!(s.camera(), camera);
    s.apply(Action::ToggleComparison);
    assert_eq!(s.camera(), camera);
    s.apply(Action::ToggleComparison);
    s.apply(Action::Undo);
    assert_eq!(s.character().encode(), original);
    assert_eq!(s.camera(), camera);
    assert!(!s.apply(Action::FrameLowerBody).geometry);
}

#[test]
fn selected_rest_cage_export_never_overwrites_or_edits() {
    let dir = Temp::new();
    let mut session = Session::new();
    assert!(session.apply(Action::Adjust(Morph::JawWidth, 500)).geometry);
    assert!(session.apply(Action::ToggleComparison).geometry);
    let before = session.character().encode();
    let path = dir.0.join("jaw.cage.glb");
    session.export_cage_morph(&path, Morph::JawWidth).unwrap();
    let original = fs::read(&path).unwrap();
    assert_eq!(
        original,
        formwright_geometry::body_morph_glb(session.character(), Morph::JawWidth).unwrap()
    );
    assert!(session.export_cage_morph(&path, Morph::ThighGirth).is_err());
    assert_eq!(fs::read(&path).unwrap(), original);
    assert_eq!(session.character().encode(), before);
    assert!(session.dirty());
    assert!(session.apply(Action::Undo).geometry);
    assert_eq!(session.character().morph(Morph::JawWidth), 0);
}

#[test]
fn face_preset_is_one_selective_edit_and_preserves_reference_on_noop() {
    use formwright_engine::FacePreset;
    let mut session = Session::new();
    assert!(session.apply(Action::Adjust(Morph::Height, 500)).geometry);
    assert!(session.apply(Action::Adjust(Morph::Smile, 300)).geometry);
    let before = session.character().clone();
    assert!(
        session
            .apply(Action::FacePreset(FacePreset::Angular))
            .geometry
    );
    let after = session.character().clone();
    assert_ne!(before, after);
    assert_eq!(after.morph(Morph::Height), 500);
    assert_eq!(after.morph(Morph::Smile), 300);
    assert!(
        !session
            .apply(Action::FacePreset(FacePreset::Angular))
            .redraw
    );
    assert!(session.apply(Action::Undo).geometry);
    assert_eq!(session.character(), &before);
    assert!(session.apply(Action::Redo).geometry);
    assert_eq!(session.character(), &after);
    assert!(session.dirty());
    assert!(session.apply(Action::MarkReference).redraw);
    assert!(session.apply(Action::Adjust(Morph::Height, 100)).geometry);
    assert!(session.apply(Action::ToggleComparison).geometry);
    assert!(
        !session
            .apply(Action::FacePreset(FacePreset::Angular))
            .redraw
    );
    assert!(session.is_comparing());
}

#[test]
fn pose_presets_invalidate_geometry_once_and_keep_shape_appearance() {
    use formwright_engine::{Joint, PosePreset};
    let mut s = Session::new();
    s.apply(Action::Adjust(Morph::Height, 100));
    s.apply(Action::Cycle(Appearance::Hair));
    let neutral = s.character().clone();
    assert!(!s.apply(Action::PosePreset(PosePreset::Neutral)).geometry);
    assert!(s.apply(Action::PosePreset(PosePreset::Step)).geometry);
    assert_eq!(s.character().joint(Joint::LeftHipFlex), 180);
    assert_eq!(s.character().morph(Morph::Height), 100);
    assert_eq!(s.character().appearance(Appearance::Hair), 1);
    let posed = s.character().clone();
    assert!(!s.apply(Action::PosePreset(PosePreset::Step)).geometry);
    assert!(s.apply(Action::Undo).geometry);
    assert_eq!(s.character(), &neutral);
    assert!(s.apply(Action::Redo).geometry);
    assert_eq!(s.character(), &posed);
}

#[test]
fn studio_light_changes_only_presentation_and_survives_framing() {
    use formwright_render::StudioLight;
    let mut s = Session::new();
    let before = s.character().encode();
    let camera = s.camera();
    assert_eq!(
        s.apply(Action::CycleLight),
        Change {
            redraw: true,
            geometry: false
        }
    );
    assert_eq!(s.camera().light, StudioLight::Soft);
    let uniform = s.camera().uniform(640, 480).unwrap();
    assert_eq!(&uniform[..11], &camera.uniform(640, 480).unwrap()[..11]);
    assert!(!s.dirty());
    s.apply(Action::FrameFace(true));
    assert_eq!(s.camera().light, StudioLight::Soft);
    assert!(!s.apply(Action::CycleLight).geometry);
    assert_eq!(s.camera().light, StudioLight::Raking);
    assert!(!s.apply(Action::CycleLight).geometry);
    assert_eq!(s.camera().light, StudioLight::Studio);
    assert_eq!(s.character().encode(), before);
    assert!(!s.apply(Action::Undo).redraw);
}

#[test]
fn sixth_hair_cycle_wraps_and_undo_restores_both_new_projects() {
    let mut session = Session::new();
    let neutral = session.character().encode();
    for i in 1..=4 {
        assert!(session.apply(Action::Cycle(Appearance::Hair)).geometry);
        assert_eq!(session.character().appearance(Appearance::Hair), i);
    }
    let saved = session.character().encode();
    assert_eq!(&saved[..8], b"FWRIGHTL");
    assert!(session.apply(Action::Cycle(Appearance::Hair)).geometry);
    assert_eq!(session.character().appearance(Appearance::Hair), 5);
    let rounded = session.character().encode();
    assert_eq!(&rounded[..8], b"FWRIGHTM");
    assert!(session.apply(Action::Cycle(Appearance::Hair)).geometry);
    assert_eq!(session.character().encode(), neutral);
    assert!(session.apply(Action::Undo).geometry);
    assert_eq!(session.character().encode(), rounded);
    assert!(session.apply(Action::Undo).geometry);
    assert_eq!(session.character().encode(), saved);
}

#[test]
fn rig_dimensions_read_working_character_without_mutation() {
    let mut session = Session::new();
    let before = session.character().encode();
    assert_eq!(session.rig_dimensions(), [348, 172, 422, 816]);
    assert_eq!(session.character().encode(), before);
    session.apply(Action::MarkReference);
    session.apply(Action::Adjust(Morph::ShoulderWidth, 1000));
    let edited = session.rig_dimensions();
    assert_eq!(edited[0], 393);
    session.apply(Action::ToggleComparison);
    assert_eq!(session.rig_dimensions(), edited);
    session.apply(Action::Undo);
    assert_eq!(session.rig_dimensions(), [348, 172, 422, 816]);
}

#[test]
fn expression_preset_edits_once_and_preserves_character_pose() {
    use formwright_engine::{ExpressionPreset, Joint};
    let mut s = Session::new();
    s.apply(Action::Adjust(Morph::Height, 100));
    s.apply(Action::AdjustJoint(Joint::HeadYaw, 150));
    let baseline = s.character().clone();
    assert!(
        !s.apply(Action::ExpressionPreset(ExpressionPreset::Neutral))
            .geometry
    );
    assert!(
        s.apply(Action::ExpressionPreset(ExpressionPreset::OpenMouth))
            .geometry
    );
    assert_eq!(s.character().morph(Morph::JawOpening), 350);
    assert_eq!(s.character().morph(Morph::Smile), 100);
    assert_eq!(s.character().joint(Joint::HeadYaw), 150);
    assert_eq!(s.character().morph(Morph::Height), 100);
    assert!(
        !s.apply(Action::ExpressionPreset(ExpressionPreset::OpenMouth))
            .geometry
    );
    assert!(s.apply(Action::Undo).geometry);
    assert_eq!(s.character(), &baseline);
    assert!(s.apply(Action::Redo).geometry);
}

#[test]
fn body_preset_preserves_face_and_expression_and_is_one_undo() {
    use formwright_engine::{Joint, ProportionPreset};
    let mut s = Session::new();
    assert!(s.apply(Action::Adjust(Morph::JawWidth, 400)).geometry);
    assert!(s.apply(Action::Adjust(Morph::Smile, 300)).geometry);
    assert!(s.apply(Action::Adjust(Morph::JawOpening, 350)).geometry);
    assert!(
        s.apply(Action::AdjustJoint(Joint::LeftElbowBend, 400))
            .geometry
    );
    let before = s.character().clone();
    assert!(
        s.apply(Action::BodyPreset(ProportionPreset::Broad))
            .geometry
    );
    let after = s.character().clone();
    assert_eq!(after.morph(Morph::JawWidth), 400);
    assert_eq!(after.morph(Morph::Smile), 300);
    assert_eq!(after.morph(Morph::JawOpening), 350);
    assert_eq!(after.morph(Morph::ShoulderWidth), 500);
    assert_eq!(after.joint(Joint::LeftElbowBend), 400);
    assert!(!s.apply(Action::BodyPreset(ProportionPreset::Broad)).redraw);
    assert!(s.apply(Action::Undo).geometry);
    assert_eq!(s.character(), &before);
    assert!(s.apply(Action::Redo).geometry);
    assert_eq!(s.character(), &after);
    assert!(s.apply(Action::MarkReference).redraw);
    assert!(s.apply(Action::Adjust(Morph::JawWidth, 100)).geometry);
    assert!(s.apply(Action::ToggleComparison).geometry);
    assert!(!s.apply(Action::BodyPreset(ProportionPreset::Broad)).redraw);
    assert!(s.is_comparing());
}

#[test]
fn copy_pose_from_validated_file_keeps_target_identity_and_baseline() {
    let d = Temp::new();
    let source_path = d.0.join("source.formwright");
    let target_path = d.0.join("target.formwright");
    let mut source = Session::new();
    source.apply(Action::Adjust(Morph::HeadWidth, -800));
    source.apply(Action::AdjustJoint(Joint::HeadPitch, 300));
    source.apply(Action::AdjustJoint(Joint::HeadRoll, -250));
    source.save(&source_path).unwrap();
    let source_bytes = fs::read(&source_path).unwrap();
    let mut target = Session::new();
    target.apply(Action::Adjust(Morph::HeadWidth, 700));
    target.apply(Action::Cycle(Appearance::Skin));
    target.apply(Action::AdjustJoint(Joint::RightKneeBend, 450));
    target.save(&target_path).unwrap();
    let before = target.character().clone();
    let saved_bytes = fs::read(&target_path).unwrap();
    assert!(target.copy_pose_from(&d.0.join("missing")).is_err());
    assert_eq!(target.character(), &before);
    fs::write(d.0.join("bad"), b"bad").unwrap();
    assert!(target.copy_pose_from(&d.0.join("bad")).is_err());
    assert!(!target.dirty());
    assert_eq!(
        target.copy_pose_from(&source_path).unwrap(),
        Change {
            redraw: true,
            geometry: true
        }
    );
    let after = target.character().clone();
    let mut expected = formwright_engine::Editor::new(before.clone());
    assert!(expected.copy_pose(source.character()));
    assert_eq!(after, *expected.character());
    assert!(target.dirty());
    assert_eq!(
        target.copy_pose_from(&source_path).unwrap(),
        Change::default()
    );
    assert_eq!(fs::read(&target_path).unwrap(), saved_bytes);
    assert_eq!(fs::read(&source_path).unwrap(), source_bytes);
    assert!(target.apply(Action::Undo).geometry);
    assert_eq!(target.character(), &before);
    assert!(!target.dirty());
    assert!(target.apply(Action::Redo).geometry);
    target.save(&target_path).unwrap();
    assert_eq!(fs::read(&target_path).unwrap(), after.encode());
    assert_eq!(fs::read(&source_path).unwrap(), source_bytes);
}

#[test]
fn copy_shape_from_validated_file_keeps_other_components_and_saved_baseline() {
    use formwright_engine::ShapeRegion;
    let d = Temp::new();
    let source_path = d.0.join("source.formwright");
    let target_path = d.0.join("target.formwright");
    let mut source = Session::new();
    source.apply(Action::Adjust(Morph::HeadWidth, -800));
    source.apply(Action::Adjust(Morph::Height, -700));
    source.apply(Action::Adjust(Morph::JawOpening, -500));
    source.save(&source_path).unwrap();
    let source_bytes = fs::read(&source_path).unwrap();
    let mut target = Session::new();
    target.apply(Action::Adjust(Morph::HeadWidth, 700));
    target.apply(Action::Adjust(Morph::Height, 400));
    target.apply(Action::Adjust(Morph::JawOpening, 350));
    target.apply(Action::Cycle(Appearance::Skin));
    target.apply(Action::AdjustJoint(Joint::HeadRoll, 250));
    target.save(&target_path).unwrap();
    let before = target.character().clone();
    let saved_bytes = fs::read(&target_path).unwrap();
    assert!(
        target
            .copy_shape_from(&d.0.join("missing"), ShapeRegion::Body)
            .is_err()
    );
    fs::write(d.0.join("bad"), b"bad").unwrap();
    assert!(
        target
            .copy_shape_from(&d.0.join("bad"), ShapeRegion::Face)
            .is_err()
    );
    assert_eq!(target.character(), &before);
    assert!(!target.dirty());
    let mut expected = formwright_engine::Editor::new(before.clone());
    for region in [ShapeRegion::Face, ShapeRegion::Body] {
        assert!(expected.copy_shape(source.character(), region));
        assert_eq!(
            target.copy_shape_from(&source_path, region).unwrap(),
            Change {
                redraw: true,
                geometry: true
            }
        );
        assert_eq!(target.character(), expected.character());
        assert!(target.dirty());
        assert_eq!(
            target.copy_shape_from(&source_path, region).unwrap(),
            Change::default()
        );
        assert_eq!(fs::read(&target_path).unwrap(), saved_bytes);
    }
    let after = target.character().clone();
    assert!(target.apply(Action::Undo).geometry);
    assert!(target.apply(Action::Undo).geometry);
    assert_eq!(target.character(), &before);
    assert!(!target.dirty());
    assert!(target.apply(Action::Redo).geometry);
    assert!(target.apply(Action::Redo).geometry);
    target.save(&target_path).unwrap();
    assert_eq!(fs::read(&target_path).unwrap(), after.encode());
    assert_eq!(fs::read(&source_path).unwrap(), source_bytes);
}

#[test]
fn copy_expression_from_validated_file_preserves_identity_and_saved_baseline() {
    let d = Temp::new();
    let source_path = d.0.join("source.formwright");
    let target_path = d.0.join("target.formwright");
    let mut source = Session::new();
    source.apply(Action::Adjust(Morph::HeadWidth, -800));
    source.apply(Action::Adjust(Morph::JawOpening, 350));
    source.apply(Action::Adjust(Morph::LidClosure, 600));
    source.save(&source_path).unwrap();
    let source_bytes = fs::read(&source_path).unwrap();
    let mut target = Session::new();
    target.apply(Action::Adjust(Morph::HeadWidth, 700));
    target.apply(Action::Adjust(Morph::Smile, 450));
    target.apply(Action::Cycle(Appearance::Skin));
    target.apply(Action::AdjustJoint(Joint::HeadRoll, 250));
    target.save(&target_path).unwrap();
    let before = target.character().clone();
    let saved_bytes = fs::read(&target_path).unwrap();
    assert!(target.copy_expression_from(&d.0.join("missing")).is_err());
    fs::write(d.0.join("bad"), b"bad").unwrap();
    assert!(target.copy_expression_from(&d.0.join("bad")).is_err());
    assert_eq!(target.character(), &before);
    assert!(!target.dirty());
    let mut expected = formwright_engine::Editor::new(before.clone());
    assert!(expected.copy_expression(source.character()));
    assert_eq!(
        target.copy_expression_from(&source_path).unwrap(),
        Change {
            redraw: true,
            geometry: true
        }
    );
    assert_eq!(target.character(), expected.character());
    assert!(target.dirty());
    assert_eq!(
        target.copy_expression_from(&source_path).unwrap(),
        Change::default()
    );
    assert_eq!(fs::read(&target_path).unwrap(), saved_bytes);
    assert!(target.apply(Action::Undo).geometry);
    assert_eq!(target.character(), &before);
    assert!(!target.dirty());
    assert_eq!(
        target.copy_expression_from(&target_path).unwrap(),
        Change::default()
    );
    assert!(target.apply(Action::Redo).geometry);
    target.save(&target_path).unwrap();
    assert_eq!(
        fs::read(&target_path).unwrap(),
        expected.character().encode()
    );
    assert_eq!(fs::read(&source_path).unwrap(), source_bytes);
}
