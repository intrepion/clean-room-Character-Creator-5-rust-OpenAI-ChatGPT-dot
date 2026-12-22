use formwright_engine::{Appearance, Character, Command, Editor, Morph};
use formwright_web::BrowserModel;
#[test]
fn browser_model_matches_shared_engine_and_roundtrips() {
    let mut model = BrowserModel::new();
    let mut engine = Editor::default();
    for (i, morph) in Morph::ALL.into_iter().enumerate() {
        let value = i as i32 * 100 - 500;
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
