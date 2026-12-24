use formwright_engine::{Appearance, Character, Command, Editor, Error, Joint, Morph};

#[test]
fn edits_differ_and_replay_identically() {
    let initial = Character::default();
    let commands = [
        Command::SetMorph(Morph::Height, 640),
        Command::SetMorph(Morph::JawWidth, -280),
        Command::SetAppearance(Appearance::Skin, 4),
    ];
    let mut a = Editor::new(initial.clone());
    let mut b = Editor::new(initial.clone());
    for command in commands {
        assert_eq!(a.apply(command), Ok(true));
        assert_eq!(b.apply(command), Ok(true));
        assert_eq!(a.character().fingerprint(), b.character().fingerprint());
    }
    assert_ne!(a.character(), &initial);
    assert_eq!(a.character().morph(Morph::Height), 640);
    assert_eq!(a.character().morph(Morph::JawWidth), -280);
    assert_eq!(a.character().appearance(Appearance::Skin), 4);
    assert_eq!(
        Character::decode(&a.character().encode()),
        Ok(a.character().clone())
    );
}

#[test]
fn invalid_edits_are_atomic_and_restore_history() {
    let mut editor = Editor::default();
    let original = editor.character().clone();
    assert!(
        editor
            .apply(Command::SetMorph(Morph::Height, 1000))
            .unwrap()
    );
    let modified = editor.character().clone();
    assert_eq!(
        editor.apply(Command::SetMorph(Morph::Height, 1001)),
        Err(Error::OutOfRange)
    );
    assert_eq!(
        editor.apply(Command::SetAppearance(Appearance::Eyes, 255)),
        Err(Error::OutOfRange)
    );
    assert_eq!(editor.character(), &modified);
    assert!(editor.undo());
    assert_eq!(editor.character(), &original);
    assert!(!editor.undo());
    assert!(!editor.apply(Command::SetMorph(Morph::Height, 0)).unwrap());
    assert!(editor.redo());
    assert_eq!(editor.character(), &modified);
    assert!(!editor.redo());
    assert!(editor.undo());
    assert!(
        editor
            .apply(Command::SetMorph(Morph::Height, -1000))
            .unwrap()
    );
    assert!(!editor.redo());
}

#[test]
fn canonical_format_rejects_malformed_data() {
    let bytes = Character::default().encode();
    assert!(!bytes.is_empty());
    for n in 0..bytes.len() {
        assert!(Character::decode(&bytes[..n]).is_err());
    }
    let mut extra = bytes.clone();
    extra.push(0);
    assert!(Character::decode(&extra).is_err());
    for n in 0..bytes.len() {
        let mut bad = bytes.clone();
        bad[n] ^= 1;
        assert!(Character::decode(&bad).is_err());
    }
}

#[test]
fn all_fields_are_independent_and_history_is_bounded() {
    let mut editor = Editor::default();
    for (i, field) in Morph::ALL.into_iter().enumerate() {
        editor
            .apply(Command::SetMorph(field, i as i16 + 1))
            .unwrap();
    }
    for field in Appearance::ALL {
        assert!(
            editor
                .apply(Command::SetAppearance(field, field.count() - 1))
                .unwrap()
        );
        assert_eq!(
            editor.apply(Command::SetAppearance(field, field.count())),
            Err(Error::OutOfRange)
        );
    }
    let saved = Character::decode(&editor.character().encode()).unwrap();
    for (i, field) in Morph::ALL.into_iter().enumerate() {
        assert_eq!(saved.morph(field), i as i16 + 1);
    }
    for field in Appearance::ALL {
        assert_eq!(saved.appearance(field), field.count() - 1);
    }
    let mut editor = Editor::default();
    for i in 1..=140 {
        assert!(editor.apply(Command::SetMorph(Morph::Height, i)).unwrap());
    }
    for _ in 0..128 {
        assert!(editor.undo());
    }
    assert!(!editor.undo());
    assert_eq!(editor.character().morph(Morph::Height), 12);
    for _ in 0..128 {
        assert!(editor.redo());
    }
    assert!(!editor.redo());
    assert_eq!(editor.character().morph(Morph::Height), 140);
}

#[test]
fn a_valid_checksum_cannot_bypass_validation() {
    fn checksum(bytes: &mut [u8]) {
        let hash = bytes[..36].iter().fold(0xcbf29ce484222325u64, |h, b| {
            (h ^ u64::from(*b)).wrapping_mul(0x100000001b3)
        });
        bytes[36..].copy_from_slice(&hash.to_le_bytes());
    }
    let mut bad_morph = Character::default().encode();
    bad_morph[8..10].copy_from_slice(&(-1001i16).to_le_bytes());
    checksum(&mut bad_morph);
    assert_eq!(Character::decode(&bad_morph), Err(Error::InvalidFile));
    let mut bad_palette = Character::default().encode();
    bad_palette[32] = 8;
    checksum(&mut bad_palette);
    assert_eq!(Character::decode(&bad_palette), Err(Error::InvalidFile));
}

#[test]
fn errors_have_distinct_messages() {
    assert_eq!(
        Error::InvalidFile.to_string(),
        "invalid or unsupported project"
    );
    assert_eq!(
        Error::OutOfRange.to_string(),
        "value outside the supported range"
    );
}

#[test]
fn extended_face_morphs_use_canonical_v6_and_legacy_projects_remain_exact() {
    use formwright_engine::Joint;
    let mut editor = Editor::default();
    let neutral = editor.character().encode();
    assert_eq!(neutral.len(), 44);
    editor
        .apply(Command::SetJoint(Joint::LeftFingerCurl, 450))
        .unwrap();
    let legacy = editor.character().encode();
    assert_eq!(&legacy[..8], b"FWRIGHT5");
    assert_eq!(legacy.len(), 82);
    for (field, value) in [
        (Morph::NoseProjection, 300),
        (Morph::MouthWidth, -400),
        (Morph::EarProjection, 500),
        (Morph::EyeOpening, -200),
    ] {
        assert!(editor.apply(Command::SetMorph(field, value)).unwrap());
    }
    let extended = editor.character().encode();
    assert_eq!(&extended[..8], b"FWRIGHT6");
    assert_eq!(extended.len(), 90);
    assert_eq!(Character::decode(&extended), Ok(editor.character().clone()));
    for n in 0..extended.len() {
        let mut bad = extended.clone();
        bad[n] ^= 1;
        assert!(Character::decode(&bad).is_err());
    }
    for field in &Morph::ALL[12..] {
        editor.apply(Command::SetMorph(*field, 0)).unwrap();
    }
    assert_eq!(editor.character().encode(), legacy);
    assert_eq!(Character::decode(&legacy).unwrap().encode(), legacy);
    editor
        .apply(Command::SetJoint(Joint::LeftFingerCurl, 0))
        .unwrap();
    assert_eq!(editor.character().encode(), neutral);
}

#[test]
fn v6_rejects_noncanonical_zero_extension_and_valid_checksum_invalid_fields() {
    fn checksum(bytes: &mut [u8]) {
        let end = bytes.len() - 8;
        let hash = bytes[..end].iter().fold(0xcbf29ce484222325u64, |h, b| {
            (h ^ u64::from(*b)).wrapping_mul(0x100000001b3)
        });
        bytes[end..].copy_from_slice(&hash.to_le_bytes());
    }
    let mut editor = Editor::default();
    editor
        .apply(Command::SetMorph(Morph::EyeOpening, 300))
        .unwrap();
    let original = editor.character().encode();
    assert_eq!(original.len(), 90);
    assert_eq!(Character::decode(&original), Ok(editor.character().clone()));
    let mut zero = original.clone();
    zero[32..40].fill(0);
    checksum(&mut zero);
    assert_eq!(Character::decode(&zero), Err(Error::InvalidFile));
    let mut bad = original.clone();
    bad[38..40].copy_from_slice(&1001i16.to_le_bytes());
    checksum(&mut bad);
    assert_eq!(Character::decode(&bad), Err(Error::InvalidFile));
    let mut bad = original.clone();
    bad[40] = 255;
    checksum(&mut bad);
    assert_eq!(Character::decode(&bad), Err(Error::InvalidFile));
}

#[test]
fn proportion_presets_are_atomic_editable_and_preserve_appearance_and_pose() {
    use formwright_engine::{Joint, ProportionPreset};
    let mut editor = Editor::default();
    editor
        .apply(Command::SetAppearance(Appearance::Skin, 4))
        .unwrap();
    editor
        .apply(Command::SetJoint(Joint::LeftElbowBend, 400))
        .unwrap();
    editor
        .apply(Command::SetMorph(Morph::NoseProjection, 600))
        .unwrap();
    let before = editor.character().clone();
    let mut fingerprints = std::collections::HashSet::new();
    for preset in ProportionPreset::ALL {
        assert!(editor.apply_preset(preset));
        let next = editor.character().clone();
        assert_eq!(next.appearance(Appearance::Skin), 4);
        assert_eq!(next.joint(Joint::LeftElbowBend), 400);
        assert!(fingerprints.insert(next.fingerprint()));
        assert_eq!(Character::decode(&next.encode()), Ok(next.clone()));
        assert!(!editor.apply_preset(preset));
        assert!(editor.undo());
        assert_eq!(editor.character(), &before);
        assert!(editor.redo());
        assert_eq!(editor.character(), &next);
        assert!(editor.undo());
        assert_eq!(editor.character(), &before);
    }
    assert!(editor.redo());
    assert!(editor.apply_preset(ProportionPreset::Balanced));
    assert!(!editor.redo());
    assert!(editor.undo());
    assert!(!editor.apply_preset(ProportionPreset::Compact));
    assert!(editor.redo());
}

#[test]
fn reference_preview_never_changes_working_project_or_undo_history() {
    let mut editor = Editor::default();
    let initial = editor.character().clone();
    assert!(!editor.is_comparing());
    assert!(!editor.toggle_comparison());
    assert!(!editor.mark_reference());
    assert!(editor.apply(Command::SetMorph(Morph::Height, 400)).unwrap());
    let working = editor.character().clone();
    assert!(editor.toggle_comparison());
    assert!(editor.is_comparing());
    assert_eq!(editor.display_character(), &initial);
    assert_eq!(editor.character(), &working);
    assert_eq!(editor.character().encode(), working.encode());
    assert!(!editor.apply(Command::SetMorph(Morph::Height, 400)).unwrap());
    assert!(editor.is_comparing());
    assert_eq!(
        editor.apply(Command::SetMorph(Morph::Height, 1001)),
        Err(Error::OutOfRange)
    );
    assert!(editor.is_comparing());
    assert!(editor.toggle_comparison());
    assert_eq!(editor.display_character(), &working);
    assert!(editor.mark_reference());
    assert!(!editor.toggle_comparison());
    assert!(editor.apply(Command::SetMorph(Morph::Height, 600)).unwrap());
    let edited = editor.character().clone();
    assert!(editor.toggle_comparison());
    assert_eq!(editor.display_character(), &working);
    assert!(editor.undo());
    assert!(!editor.is_comparing());
    assert_eq!(editor.character(), &working);
    assert!(editor.redo());
    assert_eq!(editor.character(), &edited);
    assert!(editor.toggle_comparison());
    assert!(editor.mark_reference());
    assert!(!editor.is_comparing());
    assert_eq!(editor.display_character(), &edited);
    assert!(editor.undo());
    assert!(editor.toggle_comparison());
    assert_eq!(editor.display_character(), &edited);
    assert!(editor.redo());
    assert!(!editor.is_comparing());
    let restored = Editor::new(working.clone());
    assert_eq!(restored.display_character(), &working);
}

#[test]
fn smile_v7_is_canonical_and_zero_returns_exact_v6_or_legacy() {
    let mut e = Editor::default();
    let initial = e.character().encode();
    e.apply(Command::SetMorph(Morph::Smile, 800)).unwrap();
    let smile = e.character().encode();
    assert_eq!(smile.len(), 92);
    assert_eq!(&smile[..8], b"FWRIGHT7");
    assert_eq!(Character::decode(&smile), Ok(e.character().clone()));
    assert!(e.undo());
    assert_eq!(e.character().encode(), initial);
    assert!(e.redo());
    assert_eq!(e.character().encode(), smile);
    e.apply(Command::SetMorph(Morph::Smile, 0)).unwrap();
    e.apply(Command::SetMorph(Morph::EyeOpening, -500)).unwrap();
    let v6 = e.character().encode();
    assert_eq!(&v6[..8], b"FWRIGHT6");
    assert_eq!(v6.len(), 90);
    assert_eq!(Character::decode(&v6), Ok(e.character().clone()));
    e.apply(Command::SetMorph(Morph::Smile, -750)).unwrap();
    let frown = e.character().encode();
    assert_eq!(Character::decode(&frown), Ok(e.character().clone()));
    let checksum = |b: &mut [u8]| {
        let n = b.len() - 8;
        let hash = b[..n].iter().fold(0xcbf29ce484222325u64, |h, &v| {
            (h ^ u64::from(v)).wrapping_mul(0x100000001b3)
        });
        b[n..].copy_from_slice(&hash.to_le_bytes());
    };
    let mut wrong_magic = frown.clone();
    wrong_magic[7] = b'6';
    checksum(&mut wrong_magic);
    assert_eq!(Character::decode(&wrong_magic), Err(Error::InvalidFile));
    let mut bad = frown.clone();
    bad[40..42].fill(0);
    checksum(&mut bad);
    assert_eq!(Character::decode(&bad), Err(Error::InvalidFile));
    let mut bad = frown.clone();
    bad[40..42].copy_from_slice(&1001i16.to_le_bytes());
    checksum(&mut bad);
    assert_eq!(Character::decode(&bad), Err(Error::InvalidFile));
    e.apply(Command::SetMorph(Morph::Smile, 0)).unwrap();
    assert_eq!(e.character().encode(), v6);
    e.apply(Command::SetMorph(Morph::EyeOpening, 0)).unwrap();
    assert_eq!(e.character().encode(), initial);
}

#[test]
fn independent_hair_color_v8_roundtrips_and_resets_to_exact_previous_version() {
    let mut editor = Editor::default();
    let legacy = editor.character().encode();
    editor
        .apply(Command::SetAppearance(Appearance::HairColor, 4))
        .unwrap();
    let color = editor.character().encode();
    assert_eq!(color.len(), 93);
    assert_eq!(&color[..8], b"FWRIGHT8");
    assert_eq!(color[46], 4);
    assert_eq!(Character::decode(&color), Ok(editor.character().clone()));
    assert_eq!(editor.character().appearance(Appearance::Hair), 0);
    editor
        .apply(Command::SetAppearance(Appearance::Hair, 2))
        .unwrap();
    assert_eq!(editor.character().appearance(Appearance::HairColor), 4);
    assert!(editor.undo());
    assert_eq!(editor.character().encode(), color);
    assert!(editor.undo());
    assert_eq!(editor.character().encode(), legacy);
    assert!(editor.redo());
    assert_eq!(editor.character().encode(), color);
    let rehash = |mut b: Vec<u8>| {
        let n = b.len() - 8;
        let hash = b[..n].iter().fold(0xcbf29ce484222325u64, |h, &v| {
            (h ^ u64::from(v)).wrapping_mul(0x100000001b3)
        });
        b[n..].copy_from_slice(&hash.to_le_bytes());
        b
    };
    for invalid in [0, 6, 255] {
        let mut bad = color.clone();
        bad[46] = invalid;
        assert_eq!(Character::decode(&rehash(bad)), Err(Error::InvalidFile));
    }
    let mut bad = color.clone();
    bad[7] = b'7';
    assert_eq!(Character::decode(&rehash(bad)), Err(Error::InvalidFile));
    editor
        .apply(Command::SetAppearance(Appearance::HairColor, 0))
        .unwrap();
    assert_eq!(editor.character().encode(), legacy);
    editor.apply(Command::SetMorph(Morph::Smile, 100)).unwrap();
    let v7 = editor.character().encode();
    editor
        .apply(Command::SetAppearance(Appearance::HairColor, 3))
        .unwrap();
    let v8 = editor.character().encode();
    assert_eq!(Character::decode(&v8), Ok(editor.character().clone()));
    editor
        .apply(Command::SetAppearance(Appearance::HairColor, 0))
        .unwrap();
    assert_eq!(editor.character().encode(), v7);
}

#[test]
fn lip_fullness_has_canonical_v9_and_preserves_exact_older_projects() {
    let mut e = Editor::default();
    let neutral = e.character().encode();
    e.apply(Command::SetAppearance(Appearance::HairColor, 4))
        .unwrap();
    e.apply(Command::SetMorph(Morph::Smile, -700)).unwrap();
    let v8 = e.character().encode();
    assert_eq!(v8.len(), 93);
    for amount in [-1000, 1000] {
        e.apply(Command::SetMorph(Morph::LipFullness, amount))
            .unwrap();
        let saved = e.character().encode();
        assert_eq!(saved.len(), 95);
        assert_eq!(&saved[..8], b"FWRIGHT9");
        assert_eq!(
            i16::from_le_bytes(saved[42..44].try_into().unwrap()),
            amount
        );
        assert_eq!(saved[48], 4);
        assert_eq!(Character::decode(&saved), Ok(e.character().clone()));
        assert!(
            !e.apply(Command::SetMorph(Morph::LipFullness, amount))
                .unwrap()
        );
    }
    e.apply(Command::SetMorph(Morph::LipFullness, 0)).unwrap();
    assert_eq!(e.character().encode(), v8);
    e.apply(Command::SetAppearance(Appearance::HairColor, 0))
        .unwrap();
    e.apply(Command::SetMorph(Morph::Smile, 0)).unwrap();
    assert_eq!(e.character().encode(), neutral);
    e.apply(Command::SetMorph(Morph::LipFullness, 500)).unwrap();
    let standalone = e.character().encode();
    assert_eq!(standalone[48], 0);
    assert_eq!(Character::decode(&standalone), Ok(e.character().clone()));
    assert!(e.undo());
    assert_eq!(e.character().encode(), neutral);
    assert!(e.redo());
    assert_eq!(e.character().encode(), standalone);
}

#[test]
fn lip_fullness_v9_rejects_noncanonical_zero_and_invalid_checksum_repaired_fields() {
    let mut e = Editor::default();
    e.apply(Command::SetMorph(Morph::LipFullness, 500)).unwrap();
    let good = e.character().encode();
    let repair = |b: &mut [u8]| {
        let n = b.len() - 8;
        let hash = b[..n].iter().fold(0xcbf29ce484222325u64, |h, x| {
            (h ^ u64::from(*x)).wrapping_mul(0x100000001b3)
        });
        b[n..].copy_from_slice(&hash.to_le_bytes());
    };
    for invalid in [0i16, 1001, -1001] {
        let mut b = good.clone();
        b[42..44].copy_from_slice(&invalid.to_le_bytes());
        repair(&mut b);
        assert!(Character::decode(&b).is_err());
    }
    let mut b = good.clone();
    b[48] = 9;
    repair(&mut b);
    assert!(Character::decode(&b).is_err());
    let mut b = good.clone();
    b[7] = b'8';
    repair(&mut b);
    assert!(Character::decode(&b).is_err());
}

#[test]
fn arm_length_v10_is_independent_and_old_snapshots_stay_canonical() {
    let mut e = Editor::default();
    let v1 = e.character().encode();
    e.apply(Command::SetMorph(Morph::LipFullness, 700)).unwrap();
    e.apply(Command::SetAppearance(Appearance::HairColor, 4))
        .unwrap();
    e.apply(Command::SetJoint(Joint::LeftElbowBend, 450))
        .unwrap();
    let v9 = e.character().encode();
    assert_eq!(v9.len(), 95);
    assert_eq!(&v9[..8], b"FWRIGHT9");
    for amount in [-1000, 1000] {
        e.apply(Command::SetMorph(Morph::ArmLength, amount))
            .unwrap();
        let saved = e.character().encode();
        assert_eq!(saved.len(), 97);
        assert_eq!(&saved[..8], b"FWRIGHTA");
        assert_eq!(
            i16::from_le_bytes(saved[44..46].try_into().unwrap()),
            amount
        );
        assert_eq!(e.character().morph(Morph::LipFullness), 700);
        assert_eq!(e.character().joint(Joint::LeftElbowBend), 450);
        assert_eq!(e.character().appearance(Appearance::HairColor), 4);
        assert_eq!(Character::decode(&saved), Ok(e.character().clone()));
        assert!(
            !e.apply(Command::SetMorph(Morph::ArmLength, amount))
                .unwrap()
        );
    }
    e.apply(Command::SetMorph(Morph::ArmLength, 0)).unwrap();
    assert_eq!(e.character().encode(), v9);
    let mut neutral = Editor::default();
    neutral
        .apply(Command::SetMorph(Morph::ArmLength, 500))
        .unwrap();
    let standalone = neutral.character().encode();
    assert_eq!(&standalone[..8], b"FWRIGHTA");
    assert_eq!(standalone[50], 0);
    assert_eq!(
        Character::decode(&standalone),
        Ok(neutral.character().clone())
    );
    assert!(neutral.undo());
    assert_eq!(neutral.character().encode(), v1);
    assert!(neutral.redo());
    assert_eq!(neutral.character().encode(), standalone);
}

#[test]
fn arm_length_v10_rejects_zero_extension_and_invalid_values_with_valid_checksum() {
    let mut e = Editor::default();
    e.apply(Command::SetMorph(Morph::ArmLength, 500)).unwrap();
    let saved = e.character().encode();
    for invalid in [0i16, 1001, -1001] {
        let mut b = saved.clone();
        b[44..46].copy_from_slice(&invalid.to_le_bytes());
        let n = b.len() - 8;
        let hash = b[..n].iter().fold(0xcbf29ce484222325u64, |h, x| {
            (h ^ u64::from(*x)).wrapping_mul(0x100000001b3)
        });
        b[n..].copy_from_slice(&hash.to_le_bytes());
        assert!(Character::decode(&b).is_err());
    }
    let mut b = saved;
    b[7] = b'9';
    let n = b.len() - 8;
    let hash = b[..n].iter().fold(0xcbf29ce484222325u64, |h, x| {
        (h ^ u64::from(*x)).wrapping_mul(0x100000001b3)
    });
    b[n..].copy_from_slice(&hash.to_le_bytes());
    assert!(Character::decode(&b).is_err());
}

#[test]
fn chest_depth_v11_preserves_old_formats_and_bounds() {
    let mut e = Editor::default();
    let v1 = e.character().encode();
    e.apply(Command::SetMorph(Morph::ArmLength, 500)).unwrap();
    let v10 = e.character().encode();
    assert_eq!(&v10[..8], b"FWRIGHTA");
    let mut wrong_magic = v10.clone();
    wrong_magic[7] = b'B';
    assert!(Character::decode(&wrong_magic).is_err());
    for value in [-1000, 1000] {
        assert!(
            e.apply(Command::SetMorph(Morph::ChestDepth, value))
                .unwrap()
        );
        let v11 = e.character().encode();
        assert_eq!(v11.len(), 99);
        assert_eq!(&v11[..8], b"FWRIGHTB");
        let mut wrong_magic = v11.clone();
        wrong_magic[7] = b'A';
        assert!(Character::decode(&wrong_magic).is_err());

        assert_eq!(i16::from_le_bytes(v11[46..48].try_into().unwrap()), value);
        assert_eq!(Character::decode(&v11), Ok(e.character().clone()));
        assert!(e.apply(Command::SetMorph(Morph::ChestDepth, 1001)).is_err());
        for invalid in [0i16, 1001, -1001] {
            let mut b = v11.clone();
            b[46..48].copy_from_slice(&invalid.to_le_bytes());
            let n = b.len() - 8;
            let hash = b[..n].iter().fold(0xcbf29ce484222325u64, |h, x| {
                (h ^ u64::from(*x)).wrapping_mul(0x100000001b3)
            });
            b[n..].copy_from_slice(&hash.to_le_bytes());
            assert!(Character::decode(&b).is_err());
        }
    }
    e.apply(Command::SetMorph(Morph::ChestDepth, 0)).unwrap();
    assert_eq!(e.character().encode(), v10);
    e.apply(Command::SetMorph(Morph::ArmLength, 0)).unwrap();
    assert_eq!(e.character().encode(), v1);
}

#[test]
fn authored_shape_regions_are_complete_and_stable() {
    use formwright_engine::ShapeRegion;
    let expected_body = [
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
    let body: Vec<_> = Morph::ALL
        .into_iter()
        .filter(|m| m.region() == ShapeRegion::Body)
        .collect();
    assert_eq!(body, expected_body);
    assert_eq!(
        Morph::ALL
            .into_iter()
            .filter(|m| m.region() == ShapeRegion::Face)
            .count(),
        14
    );
}

#[test]
fn independent_garment_colors_v12_preserve_old_canonical_projects() {
    let mut e = Editor::default();
    let neutral = e.character().encode();
    e.apply(Command::SetMorph(Morph::ChestDepth, 650)).unwrap();
    let v11 = e.character().encode();
    assert_eq!(&v11[..8], b"FWRIGHTB");
    for (field, value) in [(Appearance::TopColor, 4), (Appearance::BottomColor, 2)] {
        assert!(e.apply(Command::SetAppearance(field, value)).unwrap());
        assert!(
            e.apply(Command::SetAppearance(field, field.count()))
                .is_err()
        );
    }
    let v12 = e.character().encode();
    assert_eq!(&v12[..8], b"FWRIGHTC");
    assert_eq!(v12.len(), 101);
    assert_eq!(v12[53], 4);
    assert_eq!(v12[54], 2);
    assert_eq!(Character::decode(&v12), Ok(e.character().clone()));
    let mut incorrect_magic = v12.clone();
    incorrect_magic[7] = b'D';
    assert!(Character::decode(&incorrect_magic).is_err());
    assert!(e.undo());
    assert_eq!(e.character().appearance(Appearance::TopColor), 4);
    assert_eq!(e.character().appearance(Appearance::BottomColor), 0);
    assert!(e.redo());
    assert_eq!(e.character().encode(), v12);
    for (top, bottom) in [(0, 0), (7, 2), (4, 7)] {
        let mut invalid = v12.clone();
        invalid[53] = top;
        invalid[54] = bottom;
        let n = invalid.len() - 8;
        let hash = invalid[..n].iter().fold(0xcbf29ce484222325u64, |h, x| {
            (h ^ u64::from(*x)).wrapping_mul(0x100000001b3)
        });
        invalid[n..].copy_from_slice(&hash.to_le_bytes());
        assert!(Character::decode(&invalid).is_err());
    }
    e.apply(Command::SetAppearance(Appearance::TopColor, 0))
        .unwrap();
    e.apply(Command::SetAppearance(Appearance::BottomColor, 0))
        .unwrap();
    assert_eq!(e.character().encode(), v11);
    e.apply(Command::SetMorph(Morph::ChestDepth, 0)).unwrap();
    assert_eq!(e.character().encode(), neutral);
    for original in [neutral, v11] {
        let c = Character::decode(&original).unwrap();
        assert_eq!(c.appearance(Appearance::TopColor), 0);
        assert_eq!(c.appearance(Appearance::BottomColor), 0);
        assert_eq!(c.encode(), original);
    }
}

#[test]
fn signed_jaw_opening_v13_preserves_prior_canonical_projects() {
    let mut e = Editor::default();
    let neutral = e.character().encode();
    e.apply(Command::SetAppearance(Appearance::TopColor, 4))
        .unwrap();
    let v12 = e.character().encode();
    assert_eq!(&v12[..8], b"FWRIGHTC");
    assert_eq!(v12.len(), 101);
    for value in [-1000, 1000] {
        assert!(
            e.apply(Command::SetMorph(Morph::JawOpening, value))
                .unwrap()
        );
        let bytes = e.character().encode();
        assert_eq!(&bytes[..8], b"FWRIGHTD");
        assert_eq!(bytes.len(), 103);
        assert_eq!(i16::from_le_bytes(bytes[48..50].try_into().unwrap()), value);
        assert_eq!(Character::decode(&bytes), Ok(e.character().clone()));
        let mut invalid = bytes.clone();
        invalid[7] = b'E';
        assert!(Character::decode(&invalid).is_err());
        for malformed in [0i16, 1001] {
            let mut invalid = bytes.clone();
            invalid[48..50].copy_from_slice(&malformed.to_le_bytes());
            let end = invalid.len() - 8;
            let hash = invalid[..end].iter().fold(0xcbf29ce484222325u64, |h, x| {
                (h ^ u64::from(*x)).wrapping_mul(0x100000001b3)
            });
            invalid[end..].copy_from_slice(&hash.to_le_bytes());
            assert!(Character::decode(&invalid).is_err());
        }
    }
    assert!(e.apply(Command::SetMorph(Morph::JawOpening, 1001)).is_err());
    assert!(e.undo());
    assert_eq!(e.character().morph(Morph::JawOpening), -1000);
    assert!(e.redo());
    assert_eq!(e.character().morph(Morph::JawOpening), 1000);
    e.apply(Command::SetMorph(Morph::JawOpening, 0)).unwrap();
    assert_eq!(e.character().encode(), v12);
    e.apply(Command::SetAppearance(Appearance::TopColor, 0))
        .unwrap();
    assert_eq!(e.character().encode(), neutral);
    assert_eq!(Character::decode(&v12).unwrap().morph(Morph::JawOpening), 0);
}

#[test]
fn eye_gaze_is_bounded_canonical_mirrorable_and_undoable() {
    use formwright_engine::Joint;
    let mut editor = Editor::default();
    let neutral = editor.character().encode();
    assert_eq!(
        editor.apply(Command::SetJoint(Joint::EyeYaw, 301)),
        Err(formwright_engine::Error::OutOfRange)
    );
    assert_eq!(
        editor.apply(Command::SetJoint(Joint::EyePitch, -201)),
        Err(formwright_engine::Error::OutOfRange)
    );
    assert!(editor.apply(Command::SetJoint(Joint::EyeYaw, 250)).unwrap());
    assert!(
        editor
            .apply(Command::SetJoint(Joint::EyePitch, -150))
            .unwrap()
    );
    let saved = editor.character().encode();
    assert_eq!(&saved[..8], b"FWRIGHTE");
    assert_eq!(saved.len(), 107);
    let decoded = formwright_engine::Character::decode(&saved).unwrap();
    assert_eq!(decoded.joint(Joint::EyeYaw), 250);
    assert_eq!(decoded.joint(Joint::EyePitch), -150);
    assert!(editor.mirror_pose());
    assert_eq!(editor.character().joint(Joint::EyeYaw), -250);
    assert_eq!(editor.character().joint(Joint::EyePitch), -150);
    assert!(editor.undo());
    assert_eq!(editor.character().encode(), saved);
    assert!(editor.reset_pose());
    assert_eq!(editor.character().encode(), neutral);
    assert!(editor.undo());
    assert_eq!(editor.character().encode(), saved);
}

#[test]
fn gaze_v14_extension_is_minimal_and_checks_values_even_with_valid_hash() {
    use formwright_engine::Joint;
    let mut editor = Editor::default();
    editor
        .apply(Command::SetMorph(Morph::JawOpening, 500))
        .unwrap();
    let v13 = editor.character().encode();
    editor.apply(Command::SetJoint(Joint::EyeYaw, 100)).unwrap();
    let v14 = editor.character().encode();
    assert_eq!(&v14[..8], b"FWRIGHTE");
    let mut wrong_magic = v14.clone();
    wrong_magic[7] = b'F';
    assert!(Character::decode(&wrong_magic).is_err());
    let end = v14.len() - 8;
    for value in [0i16, 301] {
        let mut invalid = v14.clone();
        invalid[end - 4..end - 2].copy_from_slice(&value.to_le_bytes());
        let hash = invalid[..end].iter().fold(0xcbf29ce484222325u64, |h, x| {
            (h ^ u64::from(*x)).wrapping_mul(0x100000001b3)
        });
        invalid[end..].copy_from_slice(&hash.to_le_bytes());
        assert!(Character::decode(&invalid).is_err());
    }
    editor.apply(Command::SetJoint(Joint::EyeYaw, 0)).unwrap();
    assert_eq!(editor.character().encode(), v13);
}

#[test]
fn lid_closure_v15_is_canonical_with_and_without_gaze() {
    use formwright_engine::Joint;
    let mut editor = Editor::default();
    let neutral = editor.character().encode();
    assert!(
        editor
            .apply(Command::SetMorph(Morph::LidClosure, 1001))
            .is_err()
    );
    assert!(
        editor
            .apply(Command::SetMorph(Morph::LidClosure, 1000))
            .unwrap()
    );
    let closed = editor.character().encode();
    assert_eq!(&closed[..8], b"FWRIGHTF");
    assert_eq!(closed.len(), 109);
    assert_eq!(
        Character::decode(&closed).unwrap().morph(Morph::LidClosure),
        1000
    );
    assert!(editor.undo());
    assert_eq!(editor.character().encode(), neutral);
    assert!(editor.apply(Command::SetJoint(Joint::EyeYaw, 200)).unwrap());
    let gaze = editor.character().encode();
    assert_eq!(&gaze[..8], b"FWRIGHTE");
    assert!(
        editor
            .apply(Command::SetMorph(Morph::LidClosure, -1000))
            .unwrap()
    );
    let both = editor.character().encode();
    let decoded = Character::decode(&both).unwrap();
    assert_eq!(decoded.joint(Joint::EyeYaw), 200);
    assert_eq!(decoded.morph(Morph::LidClosure), -1000);
    assert!(editor.undo());
    assert_eq!(editor.character().encode(), gaze);
    let mut wrong_magic = closed.clone();
    wrong_magic[7] = b'G';
    assert!(Character::decode(&wrong_magic).is_err());
    let mut invalid = closed;
    invalid[50..52].copy_from_slice(&0i16.to_le_bytes());
    let end = invalid.len() - 8;
    let hash = invalid[..end].iter().fold(0xcbf29ce484222325u64, |h, x| {
        (h ^ u64::from(*x)).wrapping_mul(0x100000001b3)
    });
    invalid[end..].copy_from_slice(&hash.to_le_bytes());
    assert!(Character::decode(&invalid).is_err());
}

#[test]
fn neck_width_v16_preserves_older_project_encodings() {
    let mut editor = Editor::default();
    let neutral = editor.character().encode();
    assert!(
        editor
            .apply(Command::SetMorph(Morph::NeckWidth, 1001))
            .is_err()
    );
    assert!(
        editor
            .apply(Command::SetMorph(Morph::NeckWidth, 1000))
            .unwrap()
    );
    let wide = editor.character().encode();
    assert_eq!(wide.len(), 111);
    assert_eq!(&wide[..8], b"FWRIGHTG");
    assert_eq!(
        Character::decode(&wide).unwrap().morph(Morph::NeckWidth),
        1000
    );
    assert!(editor.undo());
    assert_eq!(editor.character().encode(), neutral);
    assert!(
        editor
            .apply(Command::SetMorph(Morph::LidClosure, 500))
            .unwrap()
    );
    let blink = editor.character().encode();
    assert_eq!(&blink[..8], b"FWRIGHTF");
    assert!(
        editor
            .apply(Command::SetMorph(Morph::NeckWidth, -1000))
            .unwrap()
    );
    let both = editor.character().encode();
    let decoded = Character::decode(&both).unwrap();
    assert_eq!(decoded.morph(Morph::LidClosure), 500);
    assert_eq!(decoded.morph(Morph::NeckWidth), -1000);
    assert!(editor.undo());
    assert_eq!(editor.character().encode(), blink);
    let mut bad = wide.clone();
    bad[7] = b'H';
    assert!(Character::decode(&bad).is_err());
    let mut invalid = wide;
    invalid[52..54].copy_from_slice(&0i16.to_le_bytes());
    let end = invalid.len() - 8;
    let hash = invalid[..end].iter().fold(0xcbf29ce484222325u64, |h, x| {
        (h ^ u64::from(*x)).wrapping_mul(0x100000001b3)
    });
    invalid[end..].copy_from_slice(&hash.to_le_bytes());
    assert!(Character::decode(&invalid).is_err());
}

#[test]
fn upper_arm_girth_v17_preserves_older_project_encodings() {
    let mut editor = Editor::default();
    let neutral = editor.character().encode();
    assert!(
        editor
            .apply(Command::SetMorph(Morph::UpperArmGirth, 1001))
            .is_err()
    );
    assert!(
        editor
            .apply(Command::SetMorph(Morph::UpperArmGirth, 1000))
            .unwrap()
    );
    let wide = editor.character().encode();
    assert_eq!(wide.len(), 113);
    assert_eq!(&wide[..8], b"FWRIGHTH");
    assert_eq!(
        Character::decode(&wide)
            .unwrap()
            .morph(Morph::UpperArmGirth),
        1000
    );
    assert!(editor.undo());
    assert_eq!(editor.character().encode(), neutral);
    assert!(
        editor
            .apply(Command::SetMorph(Morph::NeckWidth, 500))
            .unwrap()
    );
    let blink = editor.character().encode();
    assert_eq!(&blink[..8], b"FWRIGHTG");
    assert!(
        editor
            .apply(Command::SetMorph(Morph::UpperArmGirth, -1000))
            .unwrap()
    );
    let both = editor.character().encode();
    let decoded = Character::decode(&both).unwrap();
    assert_eq!(decoded.morph(Morph::NeckWidth), 500);
    assert_eq!(decoded.morph(Morph::UpperArmGirth), -1000);
    assert!(editor.undo());
    assert_eq!(editor.character().encode(), blink);
    let mut bad = wide.clone();
    bad[7] = b'I';
    assert!(Character::decode(&bad).is_err());
    let mut invalid = wide;
    invalid[54..56].copy_from_slice(&0i16.to_le_bytes());
    let end = invalid.len() - 8;
    let hash = invalid[..end].iter().fold(0xcbf29ce484222325u64, |h, x| {
        (h ^ u64::from(*x)).wrapping_mul(0x100000001b3)
    });
    invalid[end..].copy_from_slice(&hash.to_le_bytes());
    assert!(Character::decode(&invalid).is_err());
}

#[test]
fn forearm_twist_v18_preserves_prior_versions_and_mirrors_anatomical_axes() {
    use formwright_engine::{PROJECT_V17_BYTES, PROJECT_V18_BYTES};
    let mut editor = Editor::default();
    let neutral = editor.character().encode();
    for (joint, value) in [
        (Joint::LeftForearmTwist, -701),
        (Joint::RightForearmTwist, 701),
    ] {
        assert_eq!(
            editor.apply(Command::SetJoint(joint, value)),
            Err(Error::OutOfRange)
        );
    }
    assert_eq!(editor.character().encode(), neutral);
    editor
        .apply(Command::SetMorph(Morph::UpperArmGirth, 500))
        .unwrap();
    editor.apply(Command::SetJoint(Joint::EyeYaw, 100)).unwrap();
    editor
        .apply(Command::SetAppearance(Appearance::HairColor, 4))
        .unwrap();
    let prior = editor.character().encode();
    assert_eq!(prior.len(), PROJECT_V17_BYTES);
    assert_eq!(&prior[..8], b"FWRIGHTH");
    assert_eq!(Character::decode(&prior).unwrap().encode(), prior);
    editor
        .apply(Command::SetJoint(Joint::LeftForearmTwist, 700))
        .unwrap();
    editor
        .apply(Command::SetJoint(Joint::RightForearmTwist, -350))
        .unwrap();
    let twisted = editor.character().encode();
    assert_eq!(twisted.len(), PROJECT_V18_BYTES);
    assert_eq!(twisted.len(), 117);
    assert_eq!(&twisted[..8], b"FWRIGHTI");
    let mut wrong_magic = twisted.clone();
    wrong_magic[7] = b'H';
    assert!(Character::decode(&wrong_magic).is_err());
    let decoded = Character::decode(&twisted).unwrap();
    assert_eq!(decoded.encode(), twisted);
    assert_eq!(decoded.joint(Joint::LeftForearmTwist), 700);
    assert_eq!(decoded.joint(Joint::RightForearmTwist), -350);
    assert!(editor.mirror_pose());
    assert_eq!(editor.character().joint(Joint::LeftForearmTwist), -350);
    assert_eq!(editor.character().joint(Joint::RightForearmTwist), 700);
    assert_eq!(editor.character().joint(Joint::EyeYaw), -100);
    assert!(editor.undo());
    assert_eq!(editor.character().encode(), twisted);
    editor
        .apply(Command::SetJoint(Joint::LeftForearmTwist, 0))
        .unwrap();
    editor
        .apply(Command::SetJoint(Joint::RightForearmTwist, 0))
        .unwrap();
    assert_eq!(editor.character().encode(), prior);
    let mut noncanonical = twisted.clone();
    let end = noncanonical.len() - 8;
    noncanonical[end - 4..end].fill(0);
    let hash = noncanonical[..end]
        .iter()
        .fold(0xcbf29ce484222325u64, |h, x| {
            (h ^ u64::from(*x)).wrapping_mul(0x100000001b3)
        });
    noncanonical[end..].copy_from_slice(&hash.to_le_bytes());
    assert!(Character::decode(&noncanonical).is_err());
    let mut only = Editor::default();
    only.apply(Command::SetJoint(Joint::RightForearmTwist, -700))
        .unwrap();
    assert_eq!(&only.character().encode()[..8], b"FWRIGHTI");
    assert!(only.reset_pose());
    assert_eq!(only.character().encode(), neutral);
}

#[test]
fn hip_abduction_v19_preserves_v18_and_mirrors_anatomical_leg_angles() {
    use formwright_engine::{PROJECT_V18_BYTES, PROJECT_V19_BYTES};
    let mut e = Editor::default();
    let neutral = e.character().encode();
    assert_eq!(
        e.apply(Command::SetJoint(Joint::LeftHipAbduction, -151)),
        Err(Error::OutOfRange)
    );
    assert_eq!(
        e.apply(Command::SetJoint(Joint::RightHipAbduction, 451)),
        Err(Error::OutOfRange)
    );
    e.apply(Command::SetJoint(Joint::LeftForearmTwist, 350))
        .unwrap();
    e.apply(Command::SetJoint(Joint::LeftHipFlex, 300)).unwrap();
    let prior = e.character().encode();
    assert_eq!(&prior[..8], b"FWRIGHTI");
    assert_eq!(prior.len(), PROJECT_V18_BYTES);
    e.apply(Command::SetJoint(Joint::LeftHipAbduction, 450))
        .unwrap();
    e.apply(Command::SetJoint(Joint::RightHipAbduction, -150))
        .unwrap();
    let pose = e.character().encode();
    assert_eq!(pose.len(), PROJECT_V19_BYTES);
    assert_eq!(pose.len(), 121);
    assert_eq!(&pose[..8], b"FWRIGHTJ");
    assert_eq!(Character::decode(&pose).unwrap().encode(), pose);
    let mut wrong = pose.clone();
    wrong[7] = b'I';
    assert!(Character::decode(&wrong).is_err());
    assert!(e.mirror_pose());
    assert_eq!(e.character().joint(Joint::LeftHipAbduction), -150);
    assert_eq!(e.character().joint(Joint::RightHipAbduction), 450);
    assert_eq!(e.character().joint(Joint::RightHipFlex), 300);
    assert!(e.undo());
    assert_eq!(e.character().encode(), pose);
    e.apply(Command::SetJoint(Joint::LeftHipAbduction, 0))
        .unwrap();
    e.apply(Command::SetJoint(Joint::RightHipAbduction, 0))
        .unwrap();
    assert_eq!(e.character().encode(), prior);
    let mut noncanonical = pose.clone();
    let end = noncanonical.len() - 8;
    noncanonical[end - 4..end].fill(0);
    let hash = noncanonical[..end]
        .iter()
        .fold(0xcbf29ce484222325u64, |h, x| {
            (h ^ u64::from(*x)).wrapping_mul(0x100000001b3)
        });
    noncanonical[end..].copy_from_slice(&hash.to_le_bytes());
    assert!(Character::decode(&noncanonical).is_err());
    assert!(e.reset_pose());
    assert_eq!(e.character().encode(), neutral);
    e.apply(Command::SetJoint(Joint::RightHipAbduction, 450))
        .unwrap();
    assert_eq!(&e.character().encode()[..8], b"FWRIGHTJ");
}

#[test]
fn thigh_girth_is_independent_and_roundtrips_after_legacy_pose() {
    let mut e = Editor::default();
    e.apply(Command::SetJoint(Joint::LeftHipAbduction, 350))
        .unwrap();
    let prior = e.character().encode();
    assert_eq!(&prior[..8], b"FWRIGHTJ");
    let field = Morph::ThighGirth;
    assert_eq!(field.region(), formwright_engine::ShapeRegion::Body);
    assert_eq!(
        e.apply(Command::SetMorph(field, 1001)),
        Err(Error::OutOfRange)
    );
    e.apply(Command::SetMorph(field, 1000)).unwrap();
    let wide = e.character().encode();
    assert_eq!(&wide[..8], b"FWRIGHTK");
    assert_eq!(wide.len(), 123);
    let mut wrong = wide.clone();
    wrong[7] = b'J';
    assert!(Character::decode(&wrong).is_err());
    for invalid in [0i16, -1001, 1001] {
        let mut bad = wide.clone();
        bad[56..58].copy_from_slice(&invalid.to_le_bytes());
        let end = bad.len() - 8;
        let hash = bad[..end].iter().fold(0xcbf29ce484222325u64, |h, x| {
            (h ^ u64::from(*x)).wrapping_mul(0x100000001b3)
        });
        bad[end..].copy_from_slice(&hash.to_le_bytes());
        assert!(Character::decode(&bad).is_err());
    }
    assert_eq!(Character::decode(&wide).unwrap(), *e.character());
    assert_eq!(e.character().joint(Joint::LeftHipAbduction), 350);
    e.undo();
    assert_eq!(e.character().encode(), prior);
    e.redo();
    assert_eq!(e.character().encode(), wide);
    e.apply(Command::SetMorph(field, -1000)).unwrap();
    assert_eq!(
        Character::decode(&e.character().encode())
            .unwrap()
            .morph(field),
        -1000
    );
    e.apply(Command::SetMorph(field, 0)).unwrap();
    assert_eq!(e.character().encode(), prior);
}

#[test]
fn face_presets_edit_only_structural_face_fields_as_one_undo_step() {
    use formwright_engine::{FacePreset, Joint, ShapeRegion};
    let mut editor = Editor::default();
    for field in Morph::ALL {
        // Nonzero starting values exercise selective preservation and reset.
        assert!(editor.apply(Command::SetMorph(field, 100)).unwrap());
    }
    assert!(
        editor
            .apply(Command::SetAppearance(Appearance::Skin, 3))
            .unwrap()
    );
    assert!(
        editor
            .apply(Command::SetJoint(Joint::LeftElbowBend, 400))
            .unwrap()
    );
    let before = editor.character().clone();
    for preset in FacePreset::ALL {
        assert!(editor.apply_face_preset(preset));
        let after = editor.character().clone();
        for field in Morph::ALL {
            if field.region() == ShapeRegion::Body
                || matches!(field, Morph::Smile | Morph::JawOpening | Morph::LidClosure)
            {
                assert_eq!(before.morph(field), after.morph(field), "{field:?}");
            }
        }
        for kind in Appearance::ALL {
            assert_eq!(before.appearance(kind), after.appearance(kind));
        }
        for joint in Joint::ALL {
            assert_eq!(before.joint(joint), after.joint(joint));
        }
        assert!(!editor.apply_face_preset(preset));
        assert!(editor.undo());
        assert_eq!(editor.character(), &before);
        assert!(editor.redo());
        assert_eq!(editor.character(), &after);
        assert_eq!(Character::decode(&after.encode()).unwrap(), after);
        assert!(editor.undo());
    }
    // Applying current neutral face must not destroy an available redo.
    let mut neutral = Editor::default();
    assert!(neutral.apply_face_preset(FacePreset::Angular));
    assert!(neutral.undo());
    assert!(!neutral.apply_face_preset(FacePreset::Neutral));
    assert!(neutral.redo());
    assert!(neutral.mark_reference());
    assert!(
        neutral
            .apply(Command::SetMorph(Morph::Height, 100))
            .unwrap()
    );
    assert!(neutral.toggle_comparison());
    assert!(!neutral.apply_face_preset(FacePreset::Angular));
    assert!(neutral.is_comparing());
    assert!(neutral.apply_face_preset(FacePreset::Soft));
    assert!(!neutral.is_comparing());
}

#[test]
fn fifth_hair_style_uses_v21_and_restores_earlier_canonical_bytes() {
    let mut editor = Editor::default();
    let original = editor.character().encode();
    assert_eq!(Appearance::Hair.count(), 6);
    assert!(
        editor
            .apply(Command::SetAppearance(Appearance::Hair, 4))
            .unwrap()
    );
    let saved = editor.character().encode();
    assert_eq!(saved.len(), formwright_engine::PROJECT_V22_BYTES);
    assert_eq!(&saved[..8], b"FWRIGHTL");
    assert_eq!(Character::decode(&saved).unwrap(), *editor.character());
    assert!(editor.undo());
    assert_eq!(editor.character().encode(), original);
    assert!(editor.redo());
    assert_eq!(editor.character().encode(), saved);
    assert!(
        editor
            .apply(Command::SetAppearance(Appearance::Hair, 0))
            .unwrap()
    );
    assert_eq!(editor.character().encode(), original);

    let checksum = |b: &mut [u8]| {
        let end = b.len() - 8;
        let hash = b[..end].iter().fold(0xcbf29ce484222325u64, |h, v| {
            (h ^ u64::from(*v)).wrapping_mul(0x100000001b3)
        });
        b[end..].copy_from_slice(&hash.to_le_bytes());
    };
    let mut wrong_old = original.clone();
    wrong_old[34] = 4;
    checksum(&mut wrong_old);
    assert_eq!(Character::decode(&wrong_old), Err(Error::InvalidFile));
    let mut wrong_old_full = saved.clone();
    wrong_old_full[..8].copy_from_slice(b"FWRIGHTK");
    checksum(&mut wrong_old_full);
    assert_eq!(Character::decode(&wrong_old_full), Err(Error::InvalidFile));
    let mut redundant = saved.clone();
    redundant[8 + 2 * Morph::ALL.len() + 2] = 0;
    checksum(&mut redundant);
    assert_eq!(Character::decode(&redundant), Err(Error::InvalidFile));
    let mut invalid = saved.clone();
    invalid[8 + 2 * Morph::ALL.len() + 2] = 5;
    checksum(&mut invalid);
    assert_eq!(Character::decode(&invalid), Err(Error::InvalidFile));
}

#[test]
fn longer_bob_has_distinct_v22_and_preserves_v21() {
    let mut editor = Editor::default();
    let neutral = editor.character().encode();
    assert!(
        editor
            .apply(Command::SetAppearance(Appearance::Hair, 4))
            .unwrap()
    );
    let coiled = editor.character().encode();
    assert!(
        editor
            .apply(Command::SetAppearance(Appearance::Hair, 5))
            .unwrap()
    );
    let bob = editor.character().encode();
    assert_eq!(bob.len(), formwright_engine::PROJECT_V22_BYTES);
    assert_eq!(&bob[..8], b"FWRIGHTM");
    assert_eq!(Character::decode(&bob).unwrap(), *editor.character());
    assert!(editor.undo());
    assert_eq!(editor.character().encode(), coiled);
    assert_eq!(&coiled[..8], b"FWRIGHTL");
    assert!(editor.redo());
    assert_eq!(editor.character().encode(), bob);
    assert!(
        editor
            .apply(Command::SetAppearance(Appearance::Hair, 0))
            .unwrap()
    );
    assert_eq!(editor.character().encode(), neutral);
    for (saved, magic) in [
        (&bob, b"FWRIGHTL"),
        (&coiled, b"FWRIGHTM"),
        (&bob, b"FWRIGHTK"),
    ] {
        let mut changed = saved.clone();
        changed[..8].copy_from_slice(magic);
        let end = changed.len() - 8;
        let hash = changed[..end].iter().fold(0xcbf29ce484222325u64, |h, v| {
            (h ^ u64::from(*v)).wrapping_mul(0x100000001b3)
        });
        changed[end..].copy_from_slice(&hash.to_le_bytes());
        assert_eq!(Character::decode(&changed), Err(Error::InvalidFile));
    }
}

#[test]
fn expression_presets_are_independent_atomic_and_undoable() {
    use formwright_engine::ExpressionPreset;
    let mut editor = Editor::default();
    for cmd in [
        Command::SetMorph(Morph::HeadWidth, 300),
        Command::SetMorph(Morph::BodyMass, -250),
        Command::SetMorph(Morph::BrowHeight, 180),
        Command::SetAppearance(Appearance::Hair, 5),
        Command::SetJoint(Joint::EyeYaw, 120),
        Command::SetJoint(Joint::LeftArmRaise, 180),
    ] {
        assert!(editor.apply(cmd).unwrap());
    }
    let baseline = editor.character().encode();
    assert_eq!(
        ExpressionPreset::next_for(editor.character()),
        ExpressionPreset::GentleSmile
    );
    editor.apply(Command::SetMorph(Morph::Smile, 123)).unwrap();
    assert_eq!(
        ExpressionPreset::next_for(editor.character()),
        ExpressionPreset::Neutral
    );
    assert!(editor.undo());
    for (preset, values) in
        ExpressionPreset::ALL
            .into_iter()
            .zip([[0, 0, 0], [450, 0, 0], [100, 350, 0], [0, 0, 1000]])
    {
        let mut expected = Editor::new(editor.character().clone());
        for (field, value) in [Morph::Smile, Morph::JawOpening, Morph::LidClosure]
            .into_iter()
            .zip(values)
        {
            expected.apply(Command::SetMorph(field, value)).unwrap();
        }
        if preset == ExpressionPreset::Neutral {
            assert!(!editor.apply_expression_preset(preset));
            continue;
        }
        assert!(editor.apply_expression_preset(preset));
        let expressive = editor.character().encode();
        let next = ExpressionPreset::ALL[(preset as usize + 1) % 4];
        assert_eq!(ExpressionPreset::next_for(editor.character()), next);
        assert_eq!(expressive, expected.character().encode());
        assert_eq!(Character::decode(&expressive).unwrap(), *editor.character());
        assert!(editor.undo());
        assert_eq!(editor.character().encode(), baseline);
        assert!(!editor.apply_expression_preset(ExpressionPreset::Neutral));
        assert!(editor.redo());
        assert_eq!(editor.character().encode(), expressive);
        assert!(editor.apply_expression_preset(ExpressionPreset::Neutral));
        assert_eq!(editor.character().encode(), baseline);
    }
}

#[test]
fn body_starting_points_preserve_identity_expression_appearance_and_pose() {
    use formwright_engine::{Joint, ProportionPreset, ShapeRegion};
    let mut editor = Editor::default();
    for field in Morph::ALL {
        editor.apply(Command::SetMorph(field, 125)).unwrap();
    }
    editor
        .apply(Command::SetAppearance(Appearance::Hair, 5))
        .unwrap();
    editor
        .apply(Command::SetAppearance(Appearance::Skin, 4))
        .unwrap();
    editor
        .apply(Command::SetJoint(Joint::LeftElbowBend, 400))
        .unwrap();
    let before = editor.character().clone();
    for preset in ProportionPreset::ALL {
        let mut complete = Editor::default();
        complete.apply_preset(preset);
        assert!(editor.apply_body_preset(preset));
        let after = editor.character().clone();
        for field in Morph::ALL {
            let expected = if field.region() == ShapeRegion::Body {
                complete.character().morph(field)
            } else {
                before.morph(field)
            };
            assert_eq!(after.morph(field), expected, "{preset:?} {field:?}");
        }
        for field in Appearance::ALL {
            assert_eq!(after.appearance(field), before.appearance(field));
        }
        for field in Joint::ALL {
            assert_eq!(after.joint(field), before.joint(field));
        }
        assert!(!editor.apply_body_preset(preset));
        assert!(editor.undo());
        assert_eq!(editor.character(), &before);
        assert!(editor.redo());
        assert_eq!(editor.character(), &after);
        assert_eq!(Character::decode(&after.encode()).unwrap(), after);
        assert!(editor.undo());
    }
    let mut neutral = Editor::default();
    assert!(neutral.apply_body_preset(ProportionPreset::Broad));
    assert!(neutral.undo());
    assert!(!neutral.apply_body_preset(ProportionPreset::Balanced));
    assert!(neutral.redo());
    assert!(neutral.mark_reference());
    neutral
        .apply(Command::SetMorph(Morph::JawWidth, 200))
        .unwrap();
    assert!(neutral.toggle_comparison());
    assert!(!neutral.apply_body_preset(ProportionPreset::Broad));
    assert!(neutral.is_comparing());
    assert!(neutral.apply_body_preset(ProportionPreset::Compact));
    assert!(!neutral.is_comparing());
}

#[test]
fn pose_regions_cover_every_joint_without_changing_saved_order() {
    use formwright_engine::PoseRegion::{Arms, Core, Legs};
    assert_eq!(
        Joint::ALL.map(Joint::region),
        [
            Core, Arms, Arms, Arms, Arms, Core, Legs, Legs, Legs, Legs, Arms, Arms, Legs, Legs,
            Core, Arms, Arms, Arms, Arms, Core, Core, Arms, Arms, Legs, Legs, Core, Core
        ]
    );
}

#[test]
fn head_pitch_is_independent_mirrored_and_canonical() {
    let mut e = Editor::default();
    let neutral = e.character().encode();
    assert!(
        e.apply(Command::SetAppearance(Appearance::Hair, 5))
            .unwrap()
    );
    let bob = e.character().encode();
    assert_eq!(bob.len(), 123);
    assert_eq!(&bob[..8], b"FWRIGHTM");
    assert!(e.apply(Command::SetJoint(Joint::HeadPitch, 300)).unwrap());
    let pitched = e.character().encode();
    assert_eq!(pitched.len(), 125);
    assert_eq!(&pitched[..8], b"FWRIGHTN");
    assert_eq!(Character::decode(&pitched).unwrap(), *e.character());
    let mut wrong_magic = pitched.clone();
    wrong_magic[..8].copy_from_slice(b"FWRIGHTM");
    let end = wrong_magic.len() - 8;
    let checksum = wrong_magic[..end]
        .iter()
        .fold(0xcbf29ce484222325u64, |h, v| {
            (h ^ u64::from(*v)).wrapping_mul(0x100000001b3)
        });
    wrong_magic[end..].copy_from_slice(&checksum.to_le_bytes());
    assert_eq!(Character::decode(&wrong_magic), Err(Error::InvalidFile));
    let mut invalid = pitched.clone();
    let end = invalid.len() - 8;
    invalid[end - 2..end].fill(0);
    let checksum = invalid[..end].iter().fold(0xcbf29ce484222325u64, |h, v| {
        (h ^ u64::from(*v)).wrapping_mul(0x100000001b3)
    });
    invalid[end..].copy_from_slice(&checksum.to_le_bytes());
    assert_eq!(Character::decode(&invalid), Err(Error::InvalidFile));
    assert_eq!(e.character().joint(Joint::HeadYaw), 0);
    assert_eq!(e.character().joint(Joint::HeadPitch), 300);
    assert_eq!(
        e.apply(Command::SetJoint(Joint::HeadPitch, 301)),
        Err(Error::OutOfRange)
    );
    assert!(!e.mirror_pose());
    assert!(e.undo());
    assert_eq!(e.character().encode(), bob);
    assert!(e.redo());
    assert_eq!(e.character().encode(), pitched);
    assert!(e.apply(Command::SetJoint(Joint::HeadYaw, 200)).unwrap());
    assert!(e.mirror_pose());
    assert_eq!(e.character().joint(Joint::HeadPitch), 300);
    assert_eq!(e.character().joint(Joint::HeadYaw), -200);
    assert!(e.reset_pose());
    assert_eq!(e.character().encode(), bob);
    assert!(
        e.apply(Command::SetAppearance(Appearance::Hair, 0))
            .unwrap()
    );
    assert_eq!(e.character().encode(), neutral);
    assert!(e.apply(Command::SetJoint(Joint::HeadPitch, -300)).unwrap());
    let negative = e.character().encode();
    assert_eq!(negative.len(), 125);
    assert_eq!(
        Character::decode(&negative)
            .unwrap()
            .joint(Joint::HeadPitch),
        -300
    );
}

#[test]
fn head_roll_completes_local_orientation_and_preserves_legacy_pitch() {
    let mut solo = Editor::default();
    let neutral = solo.character().encode();
    assert!(
        solo.apply(Command::SetJoint(Joint::HeadRoll, -250))
            .unwrap()
    );
    let bytes = solo.character().encode();
    assert_eq!(&bytes[..8], b"FWRIGHTO");
    assert_eq!(Character::decode(&bytes).unwrap(), *solo.character());
    assert!(solo.undo());
    assert_eq!(solo.character().encode(), neutral);
    let mut e = Editor::default();
    assert_eq!(Joint::HeadRoll as usize, 26);
    assert_eq!(
        Joint::HeadRoll.region(),
        formwright_engine::PoseRegion::Core
    );
    e.apply(Command::SetJoint(Joint::HeadPitch, 300)).unwrap();
    e.apply(Command::SetJoint(Joint::HeadYaw, 350)).unwrap();
    e.apply(Command::SetAppearance(Appearance::Hair, 5))
        .unwrap();
    let old = e.character().encode();
    assert_eq!(old.len(), 125);
    assert_eq!(&old[..8], b"FWRIGHTN");
    assert!(e.apply(Command::SetJoint(Joint::HeadRoll, 250)).unwrap());
    let rolled = e.character().encode();
    assert_eq!(rolled.len(), 127);
    assert_eq!(&rolled[..8], b"FWRIGHTO");
    assert_eq!(&rolled[8..117], &old[8..117]);
    assert_eq!(
        i16::from_le_bytes(rolled[117..119].try_into().unwrap()),
        250
    );
    assert_eq!(Character::decode(&rolled).unwrap(), *e.character());
    for (magic, value) in [(b"FWRIGHTN", 250i16), (b"FWRIGHTO", 0i16)] {
        let mut invalid = rolled.clone();
        invalid[..8].copy_from_slice(magic);
        invalid[117..119].copy_from_slice(&value.to_le_bytes());
        let end = invalid.len() - 8;
        let checksum = invalid[..end].iter().fold(0xcbf29ce484222325u64, |h, v| {
            (h ^ u64::from(*v)).wrapping_mul(0x100000001b3)
        });
        invalid[end..].copy_from_slice(&checksum.to_le_bytes());
        assert_eq!(Character::decode(&invalid), Err(Error::InvalidFile));
    }
    assert_eq!(
        e.apply(Command::SetJoint(Joint::HeadRoll, 251)),
        Err(Error::OutOfRange)
    );
    assert!(e.mirror_pose());
    assert_eq!(e.character().joint(Joint::HeadRoll), -250);
    assert_eq!(e.character().joint(Joint::HeadPitch), 300);
    assert_eq!(e.character().joint(Joint::HeadYaw), -350);
    assert!(e.mirror_pose());
    assert_eq!(e.character().encode(), rolled);
    assert!(e.apply(Command::SetJoint(Joint::HeadRoll, 0)).unwrap());
    assert_eq!(e.character().encode(), old);
    assert!(e.undo());
    assert_eq!(e.character().encode(), rolled);
    assert!(e.redo());
    assert_eq!(e.character().encode(), old);
}

#[test]
fn copy_pose_preserves_identity_and_is_one_undoable_edit() {
    let mut source = Editor::default();
    source
        .apply(Command::SetMorph(Morph::HeadWidth, -500))
        .unwrap();
    source
        .apply(Command::SetAppearance(Appearance::Skin, 1))
        .unwrap();
    for (joint, value) in [
        (Joint::HeadYaw, 200),
        (Joint::HeadPitch, 300),
        (Joint::HeadRoll, -250),
        (Joint::LeftArmRaise, 600),
    ] {
        source.apply(Command::SetJoint(joint, value)).unwrap();
    }
    let mut target = Editor::default();
    target
        .apply(Command::SetMorph(Morph::HeadWidth, 700))
        .unwrap();
    target
        .apply(Command::SetMorph(Morph::JawOpening, 350))
        .unwrap();
    target
        .apply(Command::SetAppearance(Appearance::Hair, 5))
        .unwrap();
    target
        .apply(Command::SetJoint(Joint::RightKneeBend, 450))
        .unwrap();
    let initial = target.character().clone();
    assert!(target.copy_pose(source.character()));
    let after = target.character().clone();
    for j in Joint::ALL {
        assert_eq!(after.joint(j), source.character().joint(j));
    }
    for m in Morph::ALL {
        assert_eq!(after.morph(m), initial.morph(m));
    }
    for a in Appearance::ALL {
        assert_eq!(after.appearance(a), initial.appearance(a));
    }
    assert_eq!(Character::decode(&after.encode()).unwrap(), after);
    assert!(!target.copy_pose(source.character()));
    assert!(target.undo());
    assert_eq!(target.character(), &initial);
    // A no-op must not destroy pending redo.
    assert!(!target.copy_pose(&initial));
    assert!(target.redo());
    assert_eq!(target.character(), &after);
    assert!(target.copy_pose(&Character::default()));
    assert_eq!(&target.character().encode()[..8], b"FWRIGHTM");
}

#[test]
fn transfer_structural_face_and_body_are_independent_undoable_edits() {
    use formwright_engine::ShapeRegion;
    let mut source = Editor::default();
    for m in Morph::ALL {
        source.apply(Command::SetMorph(m, -300)).unwrap();
    }
    source
        .apply(Command::SetAppearance(Appearance::Skin, 1))
        .unwrap();
    source
        .apply(Command::SetJoint(Joint::HeadRoll, -250))
        .unwrap();
    let source_bytes = source.character().encode();
    let mut target = Editor::default();
    for m in Morph::ALL {
        target.apply(Command::SetMorph(m, 300)).unwrap();
    }
    target
        .apply(Command::SetAppearance(Appearance::Hair, 5))
        .unwrap();
    target
        .apply(Command::SetJoint(Joint::HeadPitch, 300))
        .unwrap();
    let initial = target.character().clone();
    assert!(target.copy_shape(source.character(), ShapeRegion::Face));
    let face = target.character().clone();
    for m in Morph::ALL {
        let expression = matches!(m, Morph::Smile | Morph::JawOpening | Morph::LidClosure);
        assert_eq!(
            face.morph(m),
            if m.region() == ShapeRegion::Face && !expression {
                -300
            } else {
                300
            }
        );
    }
    assert!(target.copy_shape(source.character(), ShapeRegion::Body));
    let both = target.character().clone();
    for m in Morph::ALL {
        let expression = matches!(m, Morph::Smile | Morph::JawOpening | Morph::LidClosure);
        assert_eq!(both.morph(m), if expression { 300 } else { -300 });
    }
    for j in Joint::ALL {
        assert_eq!(both.joint(j), initial.joint(j));
    }
    for a in Appearance::ALL {
        assert_eq!(both.appearance(a), initial.appearance(a));
    }
    assert!(!target.copy_shape(source.character(), ShapeRegion::Body));
    assert!(target.undo());
    assert_eq!(target.character(), &face);
    assert!(!target.copy_shape(&face, ShapeRegion::Body));
    assert!(target.redo());
    assert_eq!(target.character(), &both);
    assert!(target.undo());
    assert!(target.undo());
    assert_eq!(target.character(), &initial);
    assert_eq!(source.character().encode(), source_bytes);
}

#[test]
fn copy_expression_preserves_identity_and_history() {
    let mut source = Editor::default();
    let mut target = Editor::default();
    for field in Morph::ALL {
        source.apply(Command::SetMorph(field, -300)).unwrap();
        target.apply(Command::SetMorph(field, 300)).unwrap();
    }
    source
        .apply(Command::SetJoint(Joint::HeadRoll, -250))
        .unwrap();
    target
        .apply(Command::SetJoint(Joint::HeadPitch, 250))
        .unwrap();
    source
        .apply(Command::SetAppearance(Appearance::Hair, 5))
        .unwrap();
    target
        .apply(Command::SetAppearance(Appearance::Skin, 1))
        .unwrap();
    let original = target.character().clone();
    let source_bytes = source.character().encode();
    assert!(target.copy_expression(source.character()));
    let copied = target.character().clone();
    for field in Morph::ALL {
        let expression = matches!(field, Morph::Smile | Morph::JawOpening | Morph::LidClosure);
        assert_eq!(copied.morph(field), if expression { -300 } else { 300 });
    }
    for field in Joint::ALL {
        assert_eq!(copied.joint(field), original.joint(field));
    }
    for field in Appearance::ALL {
        assert_eq!(copied.appearance(field), original.appearance(field));
    }
    assert_eq!(Character::decode(&copied.encode()).unwrap(), copied);
    assert!(!target.copy_expression(source.character()));
    assert!(target.undo());
    assert_eq!(target.character(), &original);
    assert!(!target.copy_expression(&original));
    assert!(target.redo());
    assert_eq!(target.character(), &copied);
    assert_eq!(source.character().encode(), source_bytes);
}
