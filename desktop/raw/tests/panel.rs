use formwright_desktop::Session;
use formwright_desktop::panel::{Command, Layout, build, contains};
use formwright_engine::{Appearance, Joint, Morph, ProportionPreset};
#[test]
fn click_only_controls_inside_panel_and_resize_consistent() {
    for size in [[1280, 900], [700, 600], [300, 250], [100, 60]] {
        let layout = Layout::new(size).unwrap();
        assert_eq!(
            layout.viewport_width(),
            layout.point(0., 0.)[0].floor().max(1.) as u32
        );
        assert!(layout.viewport_width() < size[0]);
        let p = |x, y| layout.point(x, y);
        let cmd = |x, y| layout.command(p(x, y));
        assert_eq!(cmd(160., 20.), Some(Command::FrameFace(false)));
        assert_eq!(cmd(200., 20.), Some(Command::FrameFace(true)));
        assert_eq!(cmd(40., 750.), Some(Command::MarkReference));
        assert_eq!(cmd(150., 750.), Some(Command::ToggleComparison));
        assert_eq!(cmd(182., 59.), Some(Command::ResetSelected));
        for (i, preset) in ProportionPreset::ALL.into_iter().enumerate() {
            assert_eq!(
                cmd(30. + 53. * i as f32, 44.),
                Some(Command::Preset(preset))
            );
        }
        for (i, m) in Morph::ALL.into_iter().enumerate() {
            let y = 67. + i as f32 * 16.;
            assert_eq!(cmd(70., y + 10.), Some(Command::Select(m)));
            assert_eq!(cmd(168., y + 10.), Some(Command::Adjust(m, -100)));
            assert_eq!(cmd(206., y + 10.), Some(Command::Adjust(m, 100)));
        }
        for (i, j) in Joint::ALL.into_iter().take(5).enumerate() {
            let y = 550. + i as f32 * 24. + 10.;
            assert_eq!(cmd(70., y), Some(Command::ResetJoint(j)));
            assert_eq!(cmd(168., y), Some(Command::AdjustJoint(j, -150)));
            assert_eq!(cmd(206., y), Some(Command::AdjustJoint(j, 150)));
        }
        assert_eq!(cmd(70., 540.), Some(Command::TogglePosePage));
        assert_eq!(cmd(140., 540.), Some(Command::MirrorPose));
        assert_eq!(cmd(190., 540.), Some(Command::ResetPose));
        let low = layout.with_pose_page(1);
        for (i, j) in Joint::ALL.into_iter().skip(5).take(5).enumerate() {
            let y = 550. + i as f32 * 24. + 10.;
            assert_eq!(low.command(low.point(70., y)), Some(Command::ResetJoint(j)));
            assert_eq!(
                low.command(low.point(206., y)),
                Some(Command::AdjustJoint(j, 150))
            );
        }
        let distal = layout.with_pose_page(2);
        for (i, j) in Joint::ALL.into_iter().skip(10).take(5).enumerate() {
            let y = 550. + i as f32 * 24. + 10.;
            assert_eq!(
                distal.command(distal.point(70., y)),
                Some(Command::ResetJoint(j))
            );
        }
        let hands = layout.with_pose_page(3);
        for (i, j) in Joint::ALL.into_iter().skip(15).enumerate() {
            let y = 560. + i as f32 * 24.;
            assert_eq!(
                hands.command(hands.point(70., y)),
                Some(Command::ResetJoint(j))
            );
            assert_eq!(
                hands.command(hands.point(206., y)),
                Some(Command::AdjustJoint(j, 150))
            );
        }
        assert_eq!(hands.command(hands.point(70., 656.)), None);
        assert_eq!(cmd(70., 685.), Some(Command::ExportRigged));
        assert_eq!(cmd(40., 369.), Some(Command::Cycle(Appearance::Skin)));
        assert_eq!(cmd(150., 369.), Some(Command::Cycle(Appearance::Eyes)));
        assert_eq!(cmd(40., 407.), Some(Command::Undo));
        assert_eq!(cmd(150., 407.), Some(Command::Redo));
        assert_eq!(cmd(40., 441.), Some(Command::Save));
        assert_eq!(cmd(150., 441.), Some(Command::Export));
        assert_eq!(cmd(40., 475.), Some(Command::Zoom(-1)));
        assert_eq!(cmd(70., 510.), Some(Command::Cycle(Appearance::Outfit)));
        assert_eq!(cmd(150., 510.), Some(Command::Cycle(Appearance::Hair)));
        assert_eq!(cmd(200., 510.), Some(Command::Cycle(Appearance::HairColor)));
        assert_eq!(cmd(150., 475.), Some(Command::Zoom(1)));
        assert_eq!(cmd(3., 15.), None);
        assert_eq!(layout.command([0., 0.]), None);
        assert!(contains(layout.point(3., 15.), layout));
        assert!(!contains([0., 0.], layout));
        assert_eq!(layout.command([f32::NAN, 0.]), None);
        assert_eq!(layout.command([f32::INFINITY, 0.]), None);
        assert_eq!(
            layout.with_pose_page(99).command(p(70., 560.)),
            Some(Command::ResetJoint(Joint::HeadYaw))
        );
    }
    assert!(Layout::new([0, 600]).is_none());
    assert!(Layout::new([600, 0]).is_none());
}
#[test]
fn batched_panel_vertices_are_bounded_and_reflect_editor_state() {
    let session = Session::new();
    let layout = Layout::new([1200, 720]).unwrap();
    let mut vertices = Vec::new();
    build(layout, &session, Morph::Height, "READY", &mut vertices);
    let neutral = vertices.clone();
    assert!(!neutral.is_empty());
    assert!(neutral.len() % 5 == 0 && neutral.len() < 160_000);
    assert!(neutral.iter().all(|x| x.is_finite()));
    for vertex in neutral.as_chunks::<5>().0 {
        assert!((-1.0..=1.0).contains(&vertex[0]) && (-1.0..=1.0).contains(&vertex[1]));
        assert!(vertex[2..].iter().all(|c| (0.0..=1.0).contains(c)));
    }
    build(layout, &session, Morph::JawWidth, "SAVED", &mut vertices);
    assert_ne!(vertices, neutral);
    let mut changed = session;
    changed.apply(formwright_desktop::Action::Adjust(Morph::Height, 1000));
    changed.apply(formwright_desktop::Action::Cycle(Appearance::Skin));
    build(layout, &changed, Morph::Height, "READY", &mut vertices);
    assert_ne!(vertices, neutral);
    build(
        layout.with_pose_page(1),
        &changed,
        Morph::Height,
        "READY",
        &mut vertices,
    );
    assert!(vertices.len() < 160_000);
    build(
        layout.with_pose_page(2),
        &changed,
        Morph::Height,
        "READY",
        &mut vertices,
    );
    assert!(vertices.len() < 160_000);
    build(
        layout.with_pose_page(3),
        &changed,
        Morph::Height,
        "READY",
        &mut vertices,
    );
    assert!(vertices.len() < 160_000);
}

#[test]
fn panel_supports_full_glyphs_and_capped_status() {
    let session = Session::new();
    let layout = Layout::new([1280, 900]).unwrap();
    let mut a = Vec::new();
    let mut b = Vec::new();
    build(
        layout,
        &session,
        Morph::Height,
        "ABCDEFGHIJKLMNOPQRSTUVWXYZ",
        &mut a,
    );
    build(
        layout,
        &session,
        Morph::Height,
        "0123456789+-/:.* é",
        &mut b,
    );
    assert_ne!(a, b);
    let mut c = Vec::new();
    let status = "ABCDEFGHIJKLMNOPQRSTUVWXYZ012345";
    build(layout, &session, Morph::Height, status, &mut a);
    build(
        layout,
        &session,
        Morph::Height,
        &format!("{status}EXTRA"),
        &mut c,
    );
    assert_eq!(a, c);
}

#[test]
fn reference_panel_identifies_reference_with_and_without_unsaved_edits() {
    use formwright_desktop::Action;
    let mut s = Session::new();
    s.apply(Action::Adjust(Morph::Height, 300));
    let layout = Layout::new([1280, 900]).unwrap();
    let mut working = Vec::new();
    let mut compared = Vec::new();
    build(layout, &s, Morph::Height, "READY", &mut working);
    s.apply(Action::ToggleComparison);
    build(layout, &s, Morph::Height, "READY", &mut compared);
    assert_ne!(working, compared);
    let path = std::env::temp_dir().join(format!(
        "formwright-reference-panel-{}.formwright",
        std::process::id()
    ));
    s.save(&path).unwrap();
    let mut clean = Vec::new();
    build(layout, &s, Morph::Height, "READY", &mut clean);
    assert_ne!(compared, clean);
    std::fs::remove_file(path).unwrap();
}
