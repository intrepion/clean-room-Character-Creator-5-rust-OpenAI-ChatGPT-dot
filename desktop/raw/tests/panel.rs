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
        assert_eq!(cmd(24., 20.), Some(Command::FrameFoot(true)));
        assert_eq!(cmd(56., 20.), Some(Command::FrameFoot(false)));
        assert_eq!(cmd(90., 20.), Some(Command::FrameHand(true)));
        assert_eq!(cmd(124., 20.), Some(Command::FrameHand(false)));
        assert_eq!(cmd(160., 20.), Some(Command::FrameFace(false)));
        assert_eq!(cmd(200., 20.), Some(Command::FrameFace(true)));
        assert_eq!(cmd(180., 714.), Some(Command::ToggleProjection));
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
            let y = 67. + i as f32 * formwright_desktop::panel::shape_row_pitch(Morph::ALL.len());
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
        for (i, j) in Joint::ALL.into_iter().skip(15).take(4).enumerate() {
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
        let eyes = layout.with_pose_page(4);
        for (i, j) in Joint::ALL.into_iter().skip(19).take(4).enumerate() {
            let y = 560. + i as f32 * 24.;
            assert_eq!(
                eyes.command(eyes.point(70., y)),
                Some(Command::ResetJoint(j))
            );
            assert_eq!(
                eyes.command(eyes.point(168., y)),
                Some(Command::AdjustJoint(j, -150))
            );
            assert_eq!(
                eyes.command(eyes.point(206., y)),
                Some(Command::AdjustJoint(j, 150))
            );
        }
        assert_eq!(eyes.command(eyes.point(70., 656.)), None);
        let hips = layout.with_pose_page(5);
        for (i, j) in Joint::ALL.into_iter().skip(23).enumerate() {
            let y = 560. + i as f32 * 24.;
            assert_eq!(
                hips.command(hips.point(70., y)),
                Some(Command::ResetJoint(j))
            );
            assert_eq!(
                hips.command(hips.point(206., y)),
                Some(Command::AdjustJoint(j, 150))
            );
        }
        assert_eq!(hips.command(hips.point(70., 608.)), None);

        assert_eq!(cmd(70., 685.), Some(Command::ExportRigged));
        assert_eq!(cmd(150., 685.), Some(Command::ExportExpression));
        assert_eq!(cmd(190., 685.), Some(Command::ExportCage));
        assert_eq!(cmd(40., 369.), Some(Command::Cycle(Appearance::Skin)));
        assert_eq!(cmd(85., 369.), Some(Command::Cycle(Appearance::TopColor)));
        assert_eq!(
            cmd(192., 369.),
            Some(Command::Cycle(Appearance::BottomColor))
        );
        assert_eq!(cmd(150., 369.), Some(Command::Cycle(Appearance::Eyes)));
        assert_eq!(cmd(40., 407.), Some(Command::Undo));
        assert_eq!(cmd(150., 407.), Some(Command::Redo));
        assert_eq!(cmd(40., 441.), Some(Command::Save));
        assert_eq!(cmd(150., 441.), Some(Command::Export));
        assert_eq!(cmd(86., 441.), Some(Command::RecoveryCopy));
        assert_eq!(cmd(191., 441.), Some(Command::Reload));
        assert_eq!(cmd(60., 441.), None);
        assert_eq!(cmd(113., 441.), None);
        assert_eq!(cmd(165., 441.), None);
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

#[test]
fn fine_mode_changes_hit_values_and_overlay_without_replacing_character() {
    let session = Session::new();
    for size in [[1280, 900], [700, 600], [300, 250]] {
        let coarse = Layout::new(size).unwrap();
        let fine = coarse.with_fine(true);
        assert_eq!(
            coarse.command(coarse.point(40., 59.)),
            Some(Command::ToggleFine)
        );
        assert_eq!(
            fine.command(fine.point(40., 59.)),
            Some(Command::ToggleFine)
        );
        for (i, m) in Morph::ALL.into_iter().enumerate() {
            let y = 77. + i as f32 * formwright_desktop::panel::shape_row_pitch(Morph::ALL.len());
            assert_eq!(
                fine.command(fine.point(168., y)),
                Some(Command::Adjust(m, -1))
            );
            assert_eq!(
                fine.command(fine.point(206., y)),
                Some(Command::Adjust(m, 1))
            );
        }
        for (i, j) in Joint::ALL.into_iter().enumerate() {
            let (page, row) = if i >= 23 {
                (5, i - 23)
            } else if i >= 19 {
                (4, i - 19)
            } else {
                (i / 5, i % 5)
            };
            let f = fine.with_pose_page(page);
            let y = 560. + row as f32 * 24.;
            assert_eq!(
                f.command(f.point(168., y)),
                Some(Command::AdjustJoint(j, -1))
            );
            assert_eq!(
                f.command(f.point(206., y)),
                Some(Command::AdjustJoint(j, 1))
            );
        }
        let mut v = Vec::new();
        build(coarse, &session, Morph::Height, "READY", &mut v);
        let before = v.clone();
        build(fine, &session, Morph::Height, "READY", &mut v);
        assert_ne!(before, v);
        assert!(v.len() < 160_000);
        assert_eq!(
            fine.with_fine(false).command(coarse.point(206., 77.)),
            Some(Command::Adjust(Morph::Height, 100))
        );
    }
    assert!(!session.dirty());
}

#[test]
fn panel_represents_fractional_degree_pose_values() {
    let layout = Layout::new([1200, 720]).unwrap();
    let mut s = Session::new();
    let mut v = Vec::new();
    s.apply(formwright_desktop::Action::AdjustJoint(Joint::HeadYaw, -1));
    build(layout, &s, Morph::Height, "READY", &mut v);
    let before = v.clone();
    s.apply(formwright_desktop::Action::AdjustJoint(Joint::HeadYaw, -1));
    build(layout, &s, Morph::Height, "READY", &mut v);
    assert_ne!(
        before, v,
        "the displayed angle must distinguish -0.1 from -0.2 degrees"
    );
}

#[test]
fn shape_groups_filter_hit_testing_and_keep_navigation_inside_group() {
    use formwright_desktop::panel::{ShapeGroup, shape_row_pitch};
    let body = [
        Morph::Height,
        Morph::ShoulderWidth,
        Morph::WaistWidth,
        Morph::HipWidth,
        Morph::BodyMass,
        Morph::LegLength,
        Morph::ArmLength,
        Morph::ChestDepth,
        Morph::NeckWidth,
        Morph::UpperArmGirth,
        Morph::ThighGirth,
    ];
    let groups = [ShapeGroup::All, ShapeGroup::Body, ShapeGroup::Face];
    assert_eq!(groups.map(ShapeGroup::label), ["ALL/G", "BODY/G", "FACE/G"]);
    assert_eq!(
        groups.map(ShapeGroup::next),
        [ShapeGroup::Body, ShapeGroup::Face, ShapeGroup::All]
    );
    for group in groups {
        let visible: Vec<_> = Morph::ALL
            .into_iter()
            .filter(|m| group.includes(*m))
            .collect();
        assert_eq!(
            visible.len(),
            match group {
                ShapeGroup::All => 25,
                ShapeGroup::Body => 11,
                ShapeGroup::Face => 14,
            }
        );
        if group == ShapeGroup::Body {
            assert_eq!(visible, body);
        }
        for m in Morph::ALL {
            let next = group.next_morph(m);
            let expected = visible
                .iter()
                .position(|&v| v == m)
                .map_or(visible[0], |i| visible[(i + 1) % visible.len()]);
            assert_eq!(next, expected);
        }
        for size in [[1280, 900], [700, 600], [300, 250]] {
            let layout = Layout::new(size).unwrap().with_shape_group(group);
            assert_eq!(
                layout.command(layout.point(112., 59.)),
                Some(Command::ToggleShapeGroup)
            );
            for (i, &m) in visible.iter().enumerate() {
                let y = 67. + i as f32 * shape_row_pitch(visible.len()) + 10.;
                assert_eq!(
                    layout.command(layout.point(70., y)),
                    Some(Command::Select(m))
                );
                assert_eq!(
                    layout.command(layout.point(206., y)),
                    Some(Command::Adjust(m, 100))
                );
            }
            if group != ShapeGroup::All {
                assert_eq!(
                    layout.command(layout.point(70., 67. + visible.len() as f32 * 16. + 10.)),
                    None
                );
            }
            let mut v = Vec::new();
            build(layout, &Session::new(), visible[0], "READY", &mut v);
            assert!(v.len() < 160_000 && !v.is_empty());
        }
    }
}

#[test]
fn shape_rows_fit_more_controls_without_touching_appearance() {
    use formwright_desktop::panel::shape_row_pitch;
    assert_eq!(shape_row_pitch(18), 16.);
    for count in [19, 20, 24, 25] {
        let pitch = shape_row_pitch(count);
        assert!(pitch >= 12. && 67. + pitch * count as f32 <= 368.);
    }
    let layout = Layout::new([1280, 900]).unwrap();
    let pitch = shape_row_pitch(Morph::ALL.len());
    let last_y = 67. + (Morph::ALL.len() - 1) as f32 * pitch;
    assert_eq!(
        layout.command(layout.point(206., last_y + pitch - 0.1)),
        Some(Command::Adjust(Morph::ThighGirth, 100))
    );
    assert_eq!(
        layout.command(layout.point(40., 368.5)),
        Some(Command::Cycle(Appearance::Skin))
    );
    assert_eq!(layout.command(layout.point(40., 395.)), None);
    assert_eq!(layout.command(layout.point(40., 397.)), Some(Command::Undo));
}

#[test]
fn each_hand_view_highlights_only_its_own_header_button() {
    use formwright_desktop::Action;
    let mut s = Session::new();
    let layout = Layout::new([1280, 900]).unwrap();
    let mut current = Vec::new();
    build(layout, &s, Morph::Height, "READY", &mut current);
    let body = current.clone();
    s.apply(Action::FrameHand(true));
    build(layout, &s, Morph::Height, "READY", &mut current);
    let left = current.clone();
    assert_ne!(left, body);
    s.apply(Action::FrameHand(false));
    build(layout, &s, Morph::Height, "READY", &mut current);
    assert_ne!(current, left);
    assert_ne!(current, body);
    s.apply(Action::FrameFace(false));
    build(layout, &s, Morph::Height, "READY", &mut current);
    assert_eq!(current, body);
}

#[test]
fn each_foot_view_highlights_its_own_button() {
    use formwright_desktop::Action;
    let mut s = Session::new();
    let layout = Layout::new([1280, 900]).unwrap();
    let mut vertices = Vec::new();
    build(layout, &s, Morph::Height, "READY", &mut vertices);
    let body = vertices.clone();
    s.apply(Action::FrameFoot(true));
    build(layout, &s, Morph::Height, "READY", &mut vertices);
    let left = vertices.clone();
    assert_ne!(left, body);
    s.apply(Action::FrameFoot(false));
    build(layout, &s, Morph::Height, "READY", &mut vertices);
    assert_ne!(vertices, left);
    assert_ne!(vertices, body);
    s.apply(Action::FrameFace(false));
    build(layout, &s, Morph::Height, "READY", &mut vertices);
    assert_eq!(vertices, body);
}

#[test]
fn projection_toggle_updates_panel_only() {
    use formwright_desktop::Action;
    let mut s = Session::new();
    let layout = Layout::new([1280, 900]).unwrap();
    let mut vertices = Vec::new();
    build(layout, &s, Morph::Height, "READY", &mut vertices);
    let perspective = vertices.clone();
    s.apply(Action::ToggleProjection);
    build(layout, &s, Morph::Height, "READY", &mut vertices);
    assert_ne!(vertices, perspective);
    s.apply(Action::ToggleProjection);
    build(layout, &s, Morph::Height, "READY", &mut vertices);
    assert_eq!(vertices, perspective);
}

#[test]
fn dirty_reference_and_long_status_fit_fixed_overlay_budget() {
    use formwright_desktop::Action;
    let mut session = Session::new();
    session.apply(Action::Adjust(Morph::Height, 100));
    session.apply(Action::Cycle(Appearance::TopColor));
    session.apply(Action::Cycle(Appearance::BottomColor));
    session.apply(Action::MarkReference);
    session.apply(Action::Adjust(Morph::Height, 100));
    session.apply(Action::ToggleComparison);
    let mut vertices = Vec::new();
    for page in 0..formwright_desktop::panel::POSE_PAGE_COUNT {
        let layout = Layout::new([1280, 900]).unwrap().with_pose_page(page);
        for status in [
            "Unsaved changes: F5 to save, F10 to explicitly discard and close",
            "MMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMM",
        ] {
            build(layout, &session, Morph::Height, status, &mut vertices);
            assert!(
                vertices.len() <= 160_000,
                "page {page}, status {status}: {}",
                vertices.len()
            );
        }
    }
}

#[test]
fn exact_view_control_is_visible_and_changes_with_free_orbit() {
    use formwright_desktop::Action;
    let mut s = Session::new();
    let layout = Layout::new([1280, 900]).unwrap();
    assert_eq!(
        layout.command(layout.point(110., 750.)),
        Some(Command::CycleAngle)
    );
    let mut vertices = Vec::new();
    build(layout, &s, Morph::Height, "READY", &mut vertices);
    let front = vertices.clone();
    for _ in 0..3 {
        let prior = vertices.clone();
        s.apply(Action::CycleAngle);
        build(layout, &s, Morph::Height, "READY", &mut vertices);
        assert_ne!(vertices, prior);
        assert_ne!(vertices, front);
    }
    s.apply(Action::Orbit(0.2, 0.));
    build(layout, &s, Morph::Height, "READY", &mut vertices);
    assert_ne!(vertices, front);
    s.apply(Action::CycleAngle);
    build(layout, &s, Morph::Height, "READY", &mut vertices);
    assert_eq!(vertices, front);
    assert!(vertices.len() <= 160_000);
}

#[test]
fn invalid_pose_range_returns_the_first_page() {
    assert_eq!(formwright_desktop::panel::pose_range(usize::MAX), 0..5);
}

#[test]
fn lower_body_header_is_disjoint_and_highlights_only_when_selected() {
    use formwright_desktop::Action;
    let mut s = Session::new();
    let layout = Layout::new([1280, 900]).unwrap();
    assert_eq!(
        layout.command(layout.point(178., 20.)),
        Some(Command::FrameLowerBody)
    );
    assert_eq!(
        layout.command(layout.point(160., 20.)),
        Some(Command::FrameFace(false))
    );
    assert_eq!(
        layout.command(layout.point(200., 20.)),
        Some(Command::FrameFace(true))
    );
    let mut vertices = Vec::new();
    build(layout, &s, Morph::Height, "READY", &mut vertices);
    let body = vertices.clone();
    s.apply(Action::FrameLowerBody);
    build(layout, &s, Morph::Height, "READY", &mut vertices);
    assert_ne!(body, vertices);
    s.apply(Action::FrameFace(false));
    build(layout, &s, Morph::Height, "READY", &mut vertices);
    assert_eq!(body, vertices);
}

#[test]
fn face_group_header_selects_face_presets_without_moving_body_buttons() {
    use formwright_desktop::panel::ShapeGroup;
    use formwright_engine::FacePreset;
    for size in [[1280, 900], [700, 600], [300, 250]] {
        for group in [ShapeGroup::All, ShapeGroup::Body, ShapeGroup::Face] {
            let layout = Layout::new(size).unwrap().with_shape_group(group);
            for i in 0..4 {
                let expected = match group {
                    ShapeGroup::Face => Command::FacePreset(FacePreset::ALL[i]),
                    ShapeGroup::Body => Command::BodyPreset(ProportionPreset::ALL[i]),
                    ShapeGroup::All => Command::Preset(ProportionPreset::ALL[i]),
                };
                assert_eq!(
                    layout.command(layout.point(30. + 53. * i as f32, 44.)),
                    Some(expected)
                );
            }
        }
    }
}

#[test]
fn pose_preset_page_has_four_selectable_controls_and_fits_overlay() {
    use formwright_desktop::panel::{POSE_PAGE_COUNT, pose_range};
    use formwright_engine::{ExpressionPreset, PosePreset};
    assert_eq!(POSE_PAGE_COUNT, 7);
    assert!(pose_range(6).is_empty());
    for size in [[1280, 900], [640, 480]] {
        let layout = Layout::new(size).unwrap().with_pose_page(6);
        for (i, preset) in PosePreset::ALL.into_iter().enumerate() {
            let point = layout.point(59. + 106. * (i % 2) as f32, 565. + 34. * (i / 2) as f32);
            assert_eq!(layout.command(point), Some(Command::PosePreset(preset)));
        }
        for (i, preset) in ExpressionPreset::ALL.into_iter().enumerate() {
            let point = layout.point(59. + 106. * (i % 2) as f32, 629. + 24. * (i / 2) as f32);
            assert_eq!(
                layout.command(point),
                Some(Command::ExpressionPreset(preset))
            );
        }
        let mut vertices = Vec::new();
        build(
            layout,
            &Session::new(),
            Morph::Height,
            "READY",
            &mut vertices,
        );
        assert!(!vertices.is_empty() && vertices.len() <= 160_000);
    }
}

#[test]
fn lighting_button_cycles_label_without_exceeding_panel_budget() {
    use formwright_desktop::Action;
    let mut s = Session::new();
    for size in [[1280, 900], [640, 480]] {
        let layout = Layout::new(size).unwrap();
        assert_eq!(
            layout.command(layout.point(108., 714.)),
            Some(Command::CycleLight)
        );
        let mut vertices = Vec::new();
        build(layout, &s, Morph::Height, "READY", &mut vertices);
        let first = vertices.clone();
        for _ in 0..2 {
            let before = vertices.clone();
            s.apply(Action::CycleLight);
            build(layout, &s, Morph::Height, "READY", &mut vertices);
            assert_ne!(vertices, before);
            assert_ne!(vertices, first);
        }
        s.apply(Action::CycleLight);
        build(layout, &s, Morph::Height, "READY", &mut vertices);
        assert_eq!(vertices, first);
        assert!(vertices.len() <= 160_000);
    }
}

#[test]
fn pose_page_previous_wraps_and_has_a_distinct_hit_target() {
    use formwright_desktop::panel::{Command, Layout, POSE_PAGE_COUNT, previous_pose_page};
    for page in 0..POSE_PAGE_COUNT {
        assert_eq!(
            previous_pose_page(page),
            (page + POSE_PAGE_COUNT - 1) % POSE_PAGE_COUNT
        );
        let layout = Layout::new([1280, 900]).unwrap().with_pose_page(page);
        assert_eq!(
            layout.command(layout.point(19., 540.)),
            Some(Command::PreviousPosePage)
        );
        assert_eq!(
            layout.command(layout.point(70., 540.)),
            Some(Command::TogglePosePage)
        );
    }
}
