use formwright_engine::{Appearance, Character, Command, Editor, Error, Morph};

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
