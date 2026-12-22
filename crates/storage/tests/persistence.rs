use formwright_engine::{Character, Command, Editor, Morph};
use formwright_storage::{Error, load, save};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!(
            "formwright-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn different(value: i16) -> Character {
    let mut editor = Editor::default();
    editor
        .apply(Command::SetMorph(Morph::Height, value))
        .unwrap();
    editor.character().clone()
}
#[test]
fn save_reopen_update_and_refuse_divergent_copies() {
    let scratch = Scratch::new();
    let path = scratch.0.join("person.formwright");
    let a = different(100);
    let b = different(-200);
    let c = different(500);
    save(&path, None, &a).unwrap();
    assert_eq!(load(&path).unwrap(), a);
    assert!(matches!(save(&path, None, &b), Err(Error::Conflict)));
    save(&path, Some(&a), &b).unwrap();
    assert_eq!(load(&path).unwrap(), b);
    assert!(matches!(save(&path, Some(&a), &c), Err(Error::Conflict)));
    assert_eq!(load(&path).unwrap(), b);
    assert_eq!(fs::read_dir(&scratch.0).unwrap().count(), 1);
}
#[test]
fn invalid_import_is_not_overwritten_and_oversize_is_rejected() {
    let scratch = Scratch::new();
    let path = scratch.0.join("person.formwright");
    let bad = vec![7; 10_000];
    fs::write(&path, &bad).unwrap();
    assert!(matches!(load(&path), Err(Error::InvalidFile)));
    assert!(matches!(
        save(&path, Some(&Character::default()), &different(200)),
        Err(Error::InvalidFile)
    ));
    assert_eq!(fs::read(&path).unwrap(), bad);
}
#[test]
fn concurrent_writer_lock_preserves_previous_bytes() {
    let scratch = Scratch::new();
    let path = scratch.0.join("person.formwright");
    let a = different(100);
    save(&path, None, &a).unwrap();
    fs::write(scratch.0.join("person.formwright.lock"), b"").unwrap();
    assert!(matches!(
        save(&path, Some(&a), &different(200)),
        Err(Error::Busy)
    ));
    assert_eq!(load(&path).unwrap(), a);
    assert!(scratch.0.join("person.formwright.lock").exists());
}

#[test]
fn missing_destination_and_unwritable_parent_are_errors() {
    let scratch = Scratch::new();
    let path = scratch.0.join("missing.formwright");
    assert!(matches!(
        save(&path, Some(&Character::default()), &different(1)),
        Err(Error::Conflict)
    ));
    assert!(matches!(
        save(&scratch.0.join("absent/a.formwright"), None, &different(1)),
        Err(Error::Io(_))
    ));
    assert!(!path.exists());
}

#[test]
fn reporting_invalid_and_busy_projects_does_not_mutate_files() {
    let scratch = Scratch::new();
    let path = scratch.0.join("directory.formwright");
    fs::create_dir(&path).unwrap();
    let error = save(&path, None, &Character::default()).unwrap_err();
    assert!(matches!(error, Error::Io(_)));
    assert!(path.is_dir());
    assert_eq!(Error::Busy.to_string(), "project locked by another writer");
    assert_eq!(
        Error::InvalidFile.to_string(),
        "invalid or unsupported project"
    );
}

#[test]
fn pose_v2_save_reopen_conflict_and_neutral_downgrade() {
    use formwright_engine::Joint;
    let dir = Scratch::new();
    let file = dir.0.join("pose.formwright");
    let neutral = Character::default();
    save(&file, None, &neutral).unwrap();
    let mut editor = Editor::default();
    editor
        .apply(Command::SetJoint(Joint::LeftArmRaise, 600))
        .unwrap();
    save(&file, Some(&neutral), editor.character()).unwrap();
    let v2 = editor.character().encode();
    assert_eq!(fs::read(&file).unwrap(), v2);
    assert_eq!(load(&file).unwrap(), *editor.character());
    assert!(matches!(
        save(&file, Some(&neutral), &different(100)),
        Err(Error::Conflict)
    ));
    assert_eq!(fs::read(&file).unwrap(), v2);
    save(&file, Some(editor.character()), &neutral).unwrap();
    assert_eq!(fs::read(&file).unwrap(), neutral.encode());
}
