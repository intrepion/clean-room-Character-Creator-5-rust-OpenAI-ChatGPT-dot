use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
};
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "formwright-cli-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn run(dir: &Scratch, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_formwright-headless"))
        .current_dir(&dir.0)
        .args(args)
        .output()
        .unwrap()
}
#[test]
fn headless_edit_save_reopen_and_validate() {
    let dir = Scratch::new();
    assert!(run(&dir, &["new", "a.formwright"]).status.success());
    let before = run(&dir, &["inspect", "a.formwright"]);
    assert!(before.status.success());
    assert!(
        run(&dir, &["set-morph", "a.formwright", "height", "500"])
            .status
            .success()
    );
    assert!(
        run(&dir, &["set-appearance", "a.formwright", "skin", "4"])
            .status
            .success()
    );
    let after = run(&dir, &["inspect", "a.formwright"]);
    assert!(after.status.success());
    assert_ne!(before.stdout, after.stdout);
    let summary = String::from_utf8(after.stdout).unwrap();
    assert!(summary.contains("height=500"));
    assert!(summary.contains("skin=4"));
    let bytes = fs::read(dir.0.join("a.formwright")).unwrap();
    for args in [
        vec!["new", "a.formwright"],
        vec!["set-morph", "a.formwright", "height", "1001"],
        vec!["set-appearance", "a.formwright", "hair", "255"],
        vec!["set-morph", "a.formwright", "wrong", "100"],
        vec!["set-morph", "a.formwright", "height", "x"],
        vec!["inspect"],
        vec!["unknown", "a.formwright"],
    ] {
        assert!(!run(&dir, &args).status.success());
        assert_eq!(fs::read(dir.0.join("a.formwright")).unwrap(), bytes);
    }
}
#[test]
fn replay_checkpoints_match_across_independent_runs() {
    let dir = Scratch::new();
    fs::write(
        dir.0.join("commands.txt"),
        "formwright-replay 1 default\nmorph height 500\nappearance eyes 3\nmorph jaw-width -125\n",
    )
    .unwrap();
    let one = run(&dir, &["replay", "commands.txt"]);
    let two = run(&dir, &["replay", "commands.txt"]);
    assert!(one.status.success());
    assert_eq!(one.stdout, two.stdout);
    assert_eq!(String::from_utf8(one.stdout).unwrap().lines().count(), 3);
    fs::write(
        dir.0.join("invalid.txt"),
        "formwright-replay 1 default\nmorph height 9999\n",
    )
    .unwrap();
    assert!(!run(&dir, &["replay", "invalid.txt"]).status.success());
}

#[test]
fn malformed_replays_and_missing_projects_fail() {
    let dir = Scratch::new();
    for (i, bytes) in [
        b"formwright-replay 2 default\n".to_vec(),
        b"formwright-replay 1 default\nmorph height\n".to_vec(),
        b"formwright-replay 1 default\nother height 9\n".to_vec(),
        b"formwright-replay 1 default\nappearance wrong 2\n".to_vec(),
        vec![0xff],
        vec![b'a'; 65537],
    ]
    .into_iter()
    .enumerate()
    {
        let file = format!("bad-{i}.txt");
        fs::write(dir.0.join(&file), bytes).unwrap();
        assert!(!run(&dir, &["replay", &file]).status.success());
    }
    assert!(
        !run(&dir, &["inspect", "missing.formwright"])
            .status
            .success()
    );
    assert!(
        !run(&dir, &["new", "missing-dir/person.formwright"])
            .status
            .success()
    );
}

#[test]
fn invalid_palette_number_and_missing_replay_rejected() {
    let dir = Scratch::new();
    assert!(run(&dir, &["new", "a.formwright"]).status.success());
    assert!(
        !run(&dir, &["set-appearance", "a.formwright", "skin", "x"])
            .status
            .success()
    );
    assert!(!run(&dir, &["replay", "missing.txt"]).status.success());
    assert!(
        !run(&dir, &["set-morph", "missing.formwright", "height", "0"])
            .status
            .success()
    );
}
#[cfg(unix)]
#[test]
fn non_utf8_arguments_are_rejected_cleanly() {
    use std::os::unix::ffi::OsStringExt;
    let output = Command::new(env!("CARGO_BIN_EXE_formwright-headless"))
        .arg(std::ffi::OsString::from_vec(vec![0xff]))
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("UTF-8"));
}

#[test]
fn unknown_four_argument_command_is_rejected() {
    let dir = Scratch::new();
    assert!(
        !run(&dir, &["unknown", "a.formwright", "height", "500"])
            .status
            .success()
    );
    assert!(!dir.0.join("a.formwright").exists());
}
