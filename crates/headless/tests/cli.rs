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
        b"formwright-replay 25 default\n".to_vec(),
        b"formwright-replay 1 default\njoint head-yaw 100\n".to_vec(),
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

#[test]
fn pose_cli_checks_bounds_and_replay_v2() {
    let dir = Scratch::new();
    assert!(run(&dir, &["new", "pose.formwright"]).status.success());
    assert!(
        run(
            &dir,
            &["set-joint", "pose.formwright", "left-arm-raise", "600"]
        )
        .status
        .success()
    );
    let bytes = fs::read(dir.0.join("pose.formwright")).unwrap();
    assert_eq!(&bytes[..8], b"FWRIGHT2");
    assert!(
        String::from_utf8(run(&dir, &["inspect", "pose.formwright"]).stdout)
            .unwrap()
            .contains("left-arm-raise=600")
    );
    for (name, value) in [
        ("bad-joint", "0"),
        ("head-yaw", "bad"),
        ("left-arm-raise", "751"),
    ] {
        assert!(
            !run(&dir, &["set-joint", "pose.formwright", name, value])
                .status
                .success()
        );
        assert_eq!(fs::read(dir.0.join("pose.formwright")).unwrap(), bytes);
    }
    fs::write(
        dir.0.join("pose.txt"),
        "formwright-replay 2 default\njoint left-arm-raise 600\n",
    )
    .unwrap();
    let a = run(&dir, &["replay", "pose.txt"]);
    assert!(a.status.success());
    assert_eq!(a.stdout, run(&dir, &["replay", "pose.txt"]).stdout);
}

#[test]
fn replay_and_save_support_v3_but_reject_lower_joints_in_v2() {
    let dir = Scratch::new();
    fs::write(
        dir.0.join("lower.txt"),
        "formwright-replay 2 default\njoint left-hip-flex 400\n",
    )
    .unwrap();
    assert!(!run(&dir, &["replay", "lower.txt"]).status.success());
    fs::write(
        dir.0.join("lower.txt"),
        "formwright-replay 3 default\njoint left-hip-flex 400\njoint spine-yaw 100\n",
    )
    .unwrap();
    assert!(run(&dir, &["replay", "lower.txt"]).status.success());
    assert!(run(&dir, &["new", "lower.formwright"]).status.success());
    assert!(
        run(
            &dir,
            &["set-joint", "lower.formwright", "left-hip-flex", "400"]
        )
        .status
        .success()
    );
    assert_eq!(
        &fs::read(dir.0.join("lower.formwright")).unwrap()[..8],
        b"FWRIGHT3"
    );
}

#[test]
fn distal_axis_requires_replay_v4() {
    let dir = Scratch::new();
    fs::write(
        dir.0.join("distal.txt"),
        "formwright-replay 3 default\njoint left-wrist-flex 200\n",
    )
    .unwrap();
    assert!(!run(&dir, &["replay", "distal.txt"]).status.success());
    fs::write(
        dir.0.join("distal.txt"),
        "formwright-replay 4 default\njoint left-wrist-flex 200\n",
    )
    .unwrap();
    assert!(run(&dir, &["replay", "distal.txt"]).status.success());
}

#[test]
fn finger_pose_requires_v5_replay() {
    let dir = Scratch::new();
    for version in [4, 5] {
        fs::write(
            dir.0.join("fingers.txt"),
            format!("formwright-replay {version} default\njoint left-finger-curl 650\n"),
        )
        .unwrap();
        assert_eq!(
            run(&dir, &["replay", "fingers.txt"]).status.success(),
            version == 5
        );
    }
}

#[test]
fn extended_face_cli_and_replay_v6() {
    let dir = Scratch::new();
    assert!(run(&dir, &["new", "face.formwright"]).status.success());
    assert!(
        run(
            &dir,
            &["set-morph", "face.formwright", "nose-projection", "500"]
        )
        .status
        .success()
    );
    let file = fs::read(dir.0.join("face.formwright")).unwrap();
    assert_eq!(&file[..8], b"FWRIGHT6");
    assert_eq!(file.len(), 90);
    assert!(
        String::from_utf8(run(&dir, &["inspect", "face.formwright"]).stdout)
            .unwrap()
            .contains("nose-projection=500")
    );
    fs::write(
        dir.0.join("face.replay"),
        "formwright-replay 5 default\nmorph eye-opening 500\n",
    )
    .unwrap();
    assert!(!run(&dir, &["replay", "face.replay"]).status.success());
    fs::write(
        dir.0.join("face.replay"),
        "formwright-replay 6 default\nmorph eye-opening 500\n",
    )
    .unwrap();
    assert!(run(&dir, &["replay", "face.replay"]).status.success());
}

#[test]
fn smile_expression_cli_and_replay_v7() {
    let dir = Scratch::new();
    assert!(run(&dir, &["new", "face.formwright"]).status.success());
    assert!(
        run(&dir, &["set-morph", "face.formwright", "smile", "-700"])
            .status
            .success()
    );
    let bytes = fs::read(dir.0.join("face.formwright")).unwrap();
    assert_eq!(&bytes[..8], b"FWRIGHT7");
    assert_eq!(bytes.len(), 92);
    assert!(
        String::from_utf8(run(&dir, &["inspect", "face.formwright"]).stdout)
            .unwrap()
            .contains("smile=-700")
    );
    fs::write(
        dir.0.join("smile.replay"),
        "formwright-replay 6 default\nmorph smile 500\n",
    )
    .unwrap();
    assert!(!run(&dir, &["replay", "smile.replay"]).status.success());
    fs::write(
        dir.0.join("smile.replay"),
        "formwright-replay 7 default\nmorph smile 500\n",
    )
    .unwrap();
    assert!(run(&dir, &["replay", "smile.replay"]).status.success());
    assert!(
        run(&dir, &["set-morph", "face.formwright", "smile", "0"])
            .status
            .success()
    );
    assert_eq!(fs::read(dir.0.join("face.formwright")).unwrap().len(), 44);
}

#[test]
fn hair_color_cli_and_replay_v8() {
    let dir = Scratch::new();
    assert!(run(&dir, &["new", "hair.formwright"]).status.success());
    let original = fs::read(dir.0.join("hair.formwright")).unwrap();
    assert!(
        run(
            &dir,
            &["set-appearance", "hair.formwright", "hair-color", "4"]
        )
        .status
        .success()
    );
    let color = fs::read(dir.0.join("hair.formwright")).unwrap();
    assert_eq!(&color[..8], b"FWRIGHT8");
    assert_eq!(color.len(), 93);
    assert!(
        String::from_utf8(run(&dir, &["inspect", "hair.formwright"]).stdout)
            .unwrap()
            .contains("hair-color=4")
    );
    for version in [7, 8] {
        fs::write(
            dir.0.join("color.replay"),
            format!("formwright-replay {version} default\nappearance hair-color 4\n"),
        )
        .unwrap();
        assert_eq!(
            run(&dir, &["replay", "color.replay"]).status.success(),
            version == 8
        );
    }
    assert!(
        run(
            &dir,
            &["set-appearance", "hair.formwright", "hair-color", "0"]
        )
        .status
        .success()
    );
    assert_eq!(fs::read(dir.0.join("hair.formwright")).unwrap(), original);
}

#[test]
fn lip_fullness_cli_and_replay_v9() {
    let dir = Scratch::new();
    assert!(run(&dir, &["new", "lips.formwright"]).status.success());
    let original = fs::read(dir.0.join("lips.formwright")).unwrap();
    assert!(
        run(
            &dir,
            &["set-morph", "lips.formwright", "lip-fullness", "650"]
        )
        .status
        .success()
    );
    let saved = fs::read(dir.0.join("lips.formwright")).unwrap();
    assert_eq!(saved.len(), 95);
    assert_eq!(&saved[..8], b"FWRIGHT9");
    assert!(
        String::from_utf8(run(&dir, &["inspect", "lips.formwright"]).stdout)
            .unwrap()
            .contains("lip-fullness=650")
    );
    for version in [8, 9] {
        fs::write(
            dir.0.join("lips.replay"),
            format!("formwright-replay {version} default\nmorph lip-fullness 650\n"),
        )
        .unwrap();
        assert_eq!(
            run(&dir, &["replay", "lips.replay"]).status.success(),
            version == 9
        );
    }
    assert!(
        run(&dir, &["set-morph", "lips.formwright", "lip-fullness", "0"])
            .status
            .success()
    );
    assert_eq!(fs::read(dir.0.join("lips.formwright")).unwrap(), original);
}

#[test]
fn arm_length_cli_and_replay_v10() {
    let dir = Scratch::new();
    assert!(run(&dir, &["new", "arms.formwright"]).status.success());
    let original = fs::read(dir.0.join("arms.formwright")).unwrap();
    assert!(
        run(&dir, &["set-morph", "arms.formwright", "arm-length", "650"])
            .status
            .success()
    );
    let saved = fs::read(dir.0.join("arms.formwright")).unwrap();
    assert_eq!(saved.len(), 97);
    assert_eq!(&saved[..8], b"FWRIGHTA");
    assert!(
        String::from_utf8(run(&dir, &["inspect", "arms.formwright"]).stdout)
            .unwrap()
            .contains("arm-length=650")
    );
    for version in [9, 10] {
        fs::write(
            dir.0.join("arms.replay"),
            format!("formwright-replay {version} default\nmorph arm-length 650\n"),
        )
        .unwrap();
        assert_eq!(
            run(&dir, &["replay", "arms.replay"]).status.success(),
            version == 10
        );
    }
    assert!(
        run(&dir, &["set-morph", "arms.formwright", "arm-length", "0"])
            .status
            .success()
    );
    assert_eq!(fs::read(dir.0.join("arms.formwright")).unwrap(), original);
}

#[test]
fn chest_depth_cli_and_replay_v11() {
    let dir = Scratch::new();
    assert!(run(&dir, &["new", "chest.formwright"]).status.success());
    let before = fs::read(dir.0.join("chest.formwright")).unwrap();
    assert!(
        run(
            &dir,
            &["set-morph", "chest.formwright", "chest-depth", "650"]
        )
        .status
        .success()
    );
    let saved = fs::read(dir.0.join("chest.formwright")).unwrap();
    assert_eq!(saved.len(), 99);
    assert_eq!(&saved[..8], b"FWRIGHTB");
    assert!(
        String::from_utf8(run(&dir, &["inspect", "chest.formwright"]).stdout)
            .unwrap()
            .contains("chest-depth=650")
    );
    for version in [10, 11] {
        fs::write(
            dir.0.join("chest.replay"),
            format!("formwright-replay {version} default\nmorph chest-depth 650\n"),
        )
        .unwrap();
        assert_eq!(
            run(&dir, &["replay", "chest.replay"]).status.success(),
            version == 11
        );
    }
    assert!(
        run(&dir, &["set-morph", "chest.formwright", "chest-depth", "0"])
            .status
            .success()
    );
    assert_eq!(fs::read(dir.0.join("chest.formwright")).unwrap(), before);
}

#[test]
fn garment_color_cli_and_replay_v12() {
    let dir = Scratch::new();
    assert!(run(&dir, &["new", "cloth.formwright"]).status.success());
    let original = fs::read(dir.0.join("cloth.formwright")).unwrap();
    assert!(
        run(
            &dir,
            &["set-appearance", "cloth.formwright", "top-color", "4"]
        )
        .status
        .success()
    );
    assert!(
        run(
            &dir,
            &["set-appearance", "cloth.formwright", "bottom-color", "2"]
        )
        .status
        .success()
    );
    let bytes = fs::read(dir.0.join("cloth.formwright")).unwrap();
    assert_eq!(&bytes[..8], b"FWRIGHTC");
    assert_eq!(bytes.len(), 101);
    let text = String::from_utf8(run(&dir, &["inspect", "cloth.formwright"]).stdout).unwrap();
    assert!(text.contains("top-color=4") && text.contains("bottom-color=2"));
    for v in [11, 12] {
        fs::write(
            dir.0.join("cloth.replay"),
            format!(
                "formwright-replay {v} default\nappearance top-color 4\nappearance bottom-color 2\n"
            ),
        )
        .unwrap();
        assert_eq!(
            run(&dir, &["replay", "cloth.replay"]).status.success(),
            v == 12
        );
    }
    assert!(
        run(
            &dir,
            &["set-appearance", "cloth.formwright", "top-color", "0"]
        )
        .status
        .success()
    );
    assert!(
        run(
            &dir,
            &["set-appearance", "cloth.formwright", "bottom-color", "0"]
        )
        .status
        .success()
    );
    assert_eq!(fs::read(dir.0.join("cloth.formwright")).unwrap(), original);
}

#[test]
fn jaw_opening_cli_and_versioned_replay() {
    let dir = Scratch::new();
    assert!(run(&dir, &["new", "jaw.formwright"]).status.success());
    let neutral = fs::read(dir.0.join("jaw.formwright")).unwrap();
    for value in ["-1000", "1000"] {
        assert!(
            run(&dir, &["set-morph", "jaw.formwright", "jaw-opening", value])
                .status
                .success()
        );
        let v13 = fs::read(dir.0.join("jaw.formwright")).unwrap();
        assert_eq!(&v13[..8], b"FWRIGHTD");
        assert_eq!(v13.len(), 103);
        assert!(
            String::from_utf8(run(&dir, &["inspect", "jaw.formwright"]).stdout)
                .unwrap()
                .contains(&format!("jaw-opening={value}"))
        );
    }
    for v in [12, 13] {
        fs::write(
            dir.0.join("jaw.replay"),
            format!("formwright-replay {v} default\nmorph jaw-opening 1000\n"),
        )
        .unwrap();
        assert_eq!(
            run(&dir, &["replay", "jaw.replay"]).status.success(),
            v == 13
        );
    }
    assert!(
        run(&dir, &["set-morph", "jaw.formwright", "jaw-opening", "0"])
            .status
            .success()
    );
    assert_eq!(fs::read(dir.0.join("jaw.formwright")).unwrap(), neutral);
}

#[test]
fn eye_gaze_cli_and_replay_version_14() {
    let dir = Scratch::new();
    assert!(run(&dir, &["new", "gaze.formwright"]).status.success());
    let neutral = fs::read(dir.0.join("gaze.formwright")).unwrap();
    assert!(
        run(&dir, &["set-joint", "gaze.formwright", "eye-yaw", "250"])
            .status
            .success()
    );
    assert!(
        run(&dir, &["set-joint", "gaze.formwright", "eye-pitch", "-150"])
            .status
            .success()
    );
    let bytes = fs::read(dir.0.join("gaze.formwright")).unwrap();
    assert_eq!(&bytes[..8], b"FWRIGHTE");
    assert_eq!(bytes.len(), 107);
    let text = String::from_utf8(run(&dir, &["inspect", "gaze.formwright"]).stdout).unwrap();
    assert!(text.contains("eye-yaw=250") && text.contains("eye-pitch=-150"));
    for v in [13, 14] {
        fs::write(
            dir.0.join("gaze.replay"),
            format!("formwright-replay {v} default\njoint eye-yaw 250\njoint eye-pitch -150\n"),
        )
        .unwrap();
        assert_eq!(
            run(&dir, &["replay", "gaze.replay"]).status.success(),
            v == 14
        );
    }
    assert!(
        run(&dir, &["set-joint", "gaze.formwright", "eye-yaw", "0"])
            .status
            .success()
    );
    assert!(
        run(&dir, &["set-joint", "gaze.formwright", "eye-pitch", "0"])
            .status
            .success()
    );
    assert_eq!(fs::read(dir.0.join("gaze.formwright")).unwrap(), neutral);
}

#[test]
fn lid_closure_cli_and_replay_v15() {
    let dir = Scratch::new();
    assert!(run(&dir, &["new", "blink.formwright"]).status.success());
    let neutral = fs::read(dir.0.join("blink.formwright")).unwrap();
    assert!(
        run(
            &dir,
            &["set-morph", "blink.formwright", "lid-closure", "1000"]
        )
        .status
        .success()
    );
    let bytes = fs::read(dir.0.join("blink.formwright")).unwrap();
    assert_eq!(&bytes[..8], b"FWRIGHTF");
    assert_eq!(bytes.len(), 109);
    assert!(
        String::from_utf8(run(&dir, &["inspect", "blink.formwright"]).stdout)
            .unwrap()
            .contains("lid-closure=1000")
    );
    for v in [14, 15] {
        fs::write(
            dir.0.join("blink.replay"),
            format!("formwright-replay {v} default\nmorph lid-closure 1000\n"),
        )
        .unwrap();
        assert_eq!(
            run(&dir, &["replay", "blink.replay"]).status.success(),
            v == 15
        );
    }
    assert!(
        run(&dir, &["set-morph", "blink.formwright", "lid-closure", "0"])
            .status
            .success()
    );
    assert_eq!(fs::read(dir.0.join("blink.formwright")).unwrap(), neutral);
}

#[test]
fn neck_width_cli_and_replay_v16() {
    let dir = Scratch::new();
    assert!(run(&dir, &["new", "neck.formwright"]).status.success());
    let neutral = fs::read(dir.0.join("neck.formwright")).unwrap();
    assert!(
        run(
            &dir,
            &["set-morph", "neck.formwright", "neck-width", "1000"]
        )
        .status
        .success()
    );
    let bytes = fs::read(dir.0.join("neck.formwright")).unwrap();
    assert_eq!(&bytes[..8], b"FWRIGHTG");
    assert_eq!(bytes.len(), 111);
    assert!(
        String::from_utf8(run(&dir, &["inspect", "neck.formwright"]).stdout)
            .unwrap()
            .contains("neck-width=1000")
    );
    for v in [15, 16] {
        fs::write(
            dir.0.join("neck.replay"),
            format!("formwright-replay {v} default\nmorph neck-width 1000\n"),
        )
        .unwrap();
        assert_eq!(
            run(&dir, &["replay", "neck.replay"]).status.success(),
            v == 16
        );
    }
    assert!(
        run(&dir, &["set-morph", "neck.formwright", "neck-width", "0"])
            .status
            .success()
    );
    assert_eq!(fs::read(dir.0.join("neck.formwright")).unwrap(), neutral);
}

#[test]
fn upper_arm_girth_cli_and_replay_v17() {
    let dir = Scratch::new();
    assert!(run(&dir, &["new", "arm-girth.formwright"]).status.success());
    let neutral = fs::read(dir.0.join("arm-girth.formwright")).unwrap();
    assert!(
        run(
            &dir,
            &[
                "set-morph",
                "arm-girth.formwright",
                "upper-arm-girth",
                "1000"
            ]
        )
        .status
        .success()
    );
    let bytes = fs::read(dir.0.join("arm-girth.formwright")).unwrap();
    assert_eq!(&bytes[..8], b"FWRIGHTH");
    assert_eq!(bytes.len(), 113);
    assert!(
        String::from_utf8(run(&dir, &["inspect", "arm-girth.formwright"]).stdout)
            .unwrap()
            .contains("upper-arm-girth=1000")
    );
    for v in [16, 17] {
        fs::write(
            dir.0.join("arm-girth.replay"),
            format!("formwright-replay {v} default\nmorph upper-arm-girth 1000\n"),
        )
        .unwrap();
        assert_eq!(
            run(&dir, &["replay", "arm-girth.replay"]).status.success(),
            v == 17
        );
    }
    assert!(
        run(
            &dir,
            &["set-morph", "arm-girth.formwright", "upper-arm-girth", "0"]
        )
        .status
        .success()
    );
    assert_eq!(
        fs::read(dir.0.join("arm-girth.formwright")).unwrap(),
        neutral
    );
}

#[test]
fn forearm_twist_cli_and_replay_v18() {
    let dir = Scratch::new();
    assert!(run(&dir, &["new", "twist.formwright"]).status.success());
    let neutral = fs::read(dir.0.join("twist.formwright")).unwrap();
    for (name, value) in [
        ("left-forearm-twist", "700"),
        ("right-forearm-twist", "-700"),
    ] {
        assert!(
            run(&dir, &["set-joint", "twist.formwright", name, value])
                .status
                .success()
        );
    }
    let saved = fs::read(dir.0.join("twist.formwright")).unwrap();
    assert_eq!(&saved[..8], b"FWRIGHTI");
    assert_eq!(saved.len(), 117);
    let inspect = String::from_utf8(run(&dir, &["inspect", "twist.formwright"]).stdout).unwrap();
    assert!(
        inspect.contains("left-forearm-twist=700") && inspect.contains("right-forearm-twist=-700")
    );
    for version in [17, 18] {
        fs::write(dir.0.join("twist.replay"),format!("formwright-replay {version} default\njoint left-forearm-twist 700\njoint right-forearm-twist -700\n")).unwrap();
        let result = run(&dir, &["replay", "twist.replay"]);
        assert_eq!(result.status.success(), version == 18);
        if version == 18 {
            let expected = formwright_engine::Character::decode(&saved)
                .unwrap()
                .fingerprint();
            assert!(
                String::from_utf8(result.stdout)
                    .unwrap()
                    .ends_with(&format!("2 {expected:016x}\n"))
            );
        }
    }
    for name in ["left-forearm-twist", "right-forearm-twist"] {
        assert!(
            run(&dir, &["set-joint", "twist.formwright", name, "0"])
                .status
                .success()
        );
    }
    assert_eq!(fs::read(dir.0.join("twist.formwright")).unwrap(), neutral);
}

#[test]
fn hip_abduction_cli_and_replay_v19() {
    let dir = Scratch::new();
    assert!(run(&dir, &["new", "hip.formwright"]).status.success());
    let neutral = fs::read(dir.0.join("hip.formwright")).unwrap();
    for name in ["left-hip-abduction", "right-hip-abduction"] {
        assert!(
            run(&dir, &["set-joint", "hip.formwright", name, "450"])
                .status
                .success()
        );
    }
    let saved = fs::read(dir.0.join("hip.formwright")).unwrap();
    assert_eq!(&saved[..8], b"FWRIGHTJ");
    assert_eq!(saved.len(), 121);
    let inspect = String::from_utf8(run(&dir, &["inspect", "hip.formwright"]).stdout).unwrap();
    assert!(
        inspect.contains("left-hip-abduction=450") && inspect.contains("right-hip-abduction=450")
    );
    for version in [18, 19] {
        fs::write(dir.0.join("hip.replay"),format!("formwright-replay {version} default\njoint left-hip-abduction 450\njoint right-hip-abduction 450\n")).unwrap();
        let r = run(&dir, &["replay", "hip.replay"]);
        assert_eq!(r.status.success(), version == 19);
        if version == 19 {
            let expected = formwright_engine::Character::decode(&saved)
                .unwrap()
                .fingerprint();
            assert!(
                String::from_utf8(r.stdout)
                    .unwrap()
                    .ends_with(&format!("2 {expected:016x}\n"))
            );
        }
    }
    for name in ["left-hip-abduction", "right-hip-abduction"] {
        assert!(
            run(&dir, &["set-joint", "hip.formwright", name, "0"])
                .status
                .success()
        );
    }
    assert_eq!(fs::read(dir.0.join("hip.formwright")).unwrap(), neutral);
}

#[test]
fn thigh_girth_cli_and_replay_v20() {
    let dir = Scratch::new();
    assert!(run(&dir, &["new", "thigh.formwright"]).status.success());
    let prior = fs::read(dir.0.join("thigh.formwright")).unwrap();
    assert!(
        run(
            &dir,
            &["set-morph", "thigh.formwright", "thigh-girth", "1000"]
        )
        .status
        .success()
    );
    let saved = fs::read(dir.0.join("thigh.formwright")).unwrap();
    assert_eq!(&saved[..8], b"FWRIGHTK");
    assert_eq!(saved.len(), 123);
    let inspect = String::from_utf8(run(&dir, &["inspect", "thigh.formwright"]).stdout).unwrap();
    assert!(inspect.contains("thigh-girth=1000"));
    for version in [19, 20] {
        fs::write(
            dir.0.join("thigh.replay"),
            format!("formwright-replay {version} default\nmorph thigh-girth 1000\n"),
        )
        .unwrap();
        let result = run(&dir, &["replay", "thigh.replay"]);
        assert_eq!(result.status.success(), version == 20);
        if version == 20 {
            let expected = formwright_engine::Character::decode(&saved)
                .unwrap()
                .fingerprint();
            assert!(
                String::from_utf8(result.stdout)
                    .unwrap()
                    .ends_with(&format!("1 {expected:016x}\n"))
            );
        }
    }
    assert!(
        run(&dir, &["set-morph", "thigh.formwright", "thigh-girth", "0"])
            .status
            .success()
    );
    assert_eq!(fs::read(dir.0.join("thigh.formwright")).unwrap(), prior);
}

#[test]
fn fifth_hair_style_cli_and_versioned_replay() {
    let dir = Scratch::new();
    assert!(run(&dir, &["new", "crop.formwright"]).status.success());
    let neutral = fs::read(dir.0.join("crop.formwright")).unwrap();
    assert!(
        run(&dir, &["set-appearance", "crop.formwright", "hair", "4"])
            .status
            .success()
    );
    let saved = fs::read(dir.0.join("crop.formwright")).unwrap();
    assert_eq!(&saved[..8], b"FWRIGHTL");
    assert_eq!(saved.len(), 123);
    let fingerprint = formwright_engine::Character::decode(&saved)
        .unwrap()
        .fingerprint();
    for v in 1..=21 {
        fs::write(
            dir.0.join("crop.replay"),
            format!("formwright-replay {v} default\nappearance hair 4\n"),
        )
        .unwrap();
        let result = run(&dir, &["replay", "crop.replay"]);
        assert_eq!(result.status.success(), v == 21, "version {v}");
        if v == 21 {
            assert!(
                String::from_utf8(result.stdout)
                    .unwrap()
                    .ends_with(&format!("1 {fingerprint:016x}\n"))
            );
        }
    }
    assert!(
        !run(&dir, &["set-appearance", "crop.formwright", "hair", "6"])
            .status
            .success()
    );
    assert_eq!(fs::read(dir.0.join("crop.formwright")).unwrap(), saved);
    assert!(
        run(&dir, &["set-appearance", "crop.formwright", "hair", "0"])
            .status
            .success()
    );
    assert_eq!(fs::read(dir.0.join("crop.formwright")).unwrap(), neutral);
}

#[test]
fn longer_bob_cli_and_versioned_replay() {
    let dir = Scratch::new();
    assert!(run(&dir, &["new", "bob.formwright"]).status.success());
    assert!(
        run(&dir, &["set-appearance", "bob.formwright", "hair", "5"])
            .status
            .success()
    );
    let saved = fs::read(dir.0.join("bob.formwright")).unwrap();
    assert_eq!(&saved[..8], b"FWRIGHTM");
    let fingerprint = formwright_engine::Character::decode(&saved)
        .unwrap()
        .fingerprint();
    for v in 1..=22 {
        fs::write(
            dir.0.join("bob.replay"),
            format!("formwright-replay {v} default\nappearance hair 5\n"),
        )
        .unwrap();
        let result = run(&dir, &["replay", "bob.replay"]);
        assert_eq!(result.status.success(), v == 22, "version {v}");
        if v == 22 {
            assert!(
                String::from_utf8(result.stdout)
                    .unwrap()
                    .ends_with(&format!("1 {fingerprint:016x}\n"))
            );
        }
    }
}

#[test]
fn head_pitch_cli_and_v23_replay_preserve_older_formats() {
    let dir = Scratch::new();
    assert!(run(&dir, &["new", "head.formwright"]).status.success());
    let neutral = fs::read(dir.0.join("head.formwright")).unwrap();
    assert!(
        run(&dir, &["set-joint", "head.formwright", "head-pitch", "300"])
            .status
            .success()
    );
    let saved = fs::read(dir.0.join("head.formwright")).unwrap();
    assert_eq!(saved.len(), 125);
    assert_eq!(&saved[..8], b"FWRIGHTN");
    let fingerprint = formwright_engine::Character::decode(&saved)
        .unwrap()
        .fingerprint();
    for v in 1..=23 {
        fs::write(
            dir.0.join("head.replay"),
            format!("formwright-replay {v} default\njoint head-pitch 300\n"),
        )
        .unwrap();
        let result = run(&dir, &["replay", "head.replay"]);
        assert_eq!(result.status.success(), v == 23, "version {v}");
        if v == 23 {
            assert!(
                String::from_utf8(result.stdout)
                    .unwrap()
                    .ends_with(&format!("1 {fingerprint:016x}\n"))
            );
        }
    }
    assert!(
        !run(&dir, &["set-joint", "head.formwright", "head-pitch", "301"])
            .status
            .success()
    );
    assert_eq!(fs::read(dir.0.join("head.formwright")).unwrap(), saved);
    assert!(
        run(&dir, &["set-joint", "head.formwright", "head-pitch", "0"])
            .status
            .success()
    );
    assert_eq!(fs::read(dir.0.join("head.formwright")).unwrap(), neutral);
}

#[test]
fn head_roll_cli_requires_v24_and_reset_preserves_pitch_bytes() {
    let dir = Scratch::new();
    assert!(run(&dir, &["new", "roll.formwright"]).status.success());
    assert!(
        run(&dir, &["set-joint", "roll.formwright", "head-pitch", "300"])
            .status
            .success()
    );
    let old = fs::read(dir.0.join("roll.formwright")).unwrap();
    assert_eq!(&old[..8], b"FWRIGHTN");
    assert!(
        run(&dir, &["set-joint", "roll.formwright", "head-roll", "-250"])
            .status
            .success()
    );
    let rolled = fs::read(dir.0.join("roll.formwright")).unwrap();
    assert_eq!(&rolled[..8], b"FWRIGHTO");
    assert_eq!(rolled.len(), 127);
    let fingerprint = formwright_engine::Character::decode(&rolled)
        .unwrap()
        .fingerprint();
    for v in 1..=24 {
        fs::write(
            dir.0.join("roll.replay"),
            format!("formwright-replay {v} default\njoint head-pitch 300\njoint head-roll -250\n"),
        )
        .unwrap();
        let result = run(&dir, &["replay", "roll.replay"]);
        assert_eq!(result.status.success(), v == 24);
        if v == 24 {
            assert!(
                String::from_utf8(result.stdout)
                    .unwrap()
                    .contains(&format!("{fingerprint:016x}"))
            );
        }
    }
    assert!(
        !run(&dir, &["set-joint", "roll.formwright", "head-roll", "251"])
            .status
            .success()
    );
    assert_eq!(fs::read(dir.0.join("roll.formwright")).unwrap(), rolled);
    assert!(
        run(&dir, &["set-joint", "roll.formwright", "head-roll", "0"])
            .status
            .success()
    );
    assert_eq!(fs::read(dir.0.join("roll.formwright")).unwrap(), old);
}

#[test]
fn copy_pose_cli_transfers_only_joints_and_preserves_both_files_on_invalid_source() {
    let dir = Scratch::new();
    for file in ["target.formwright", "source.formwright"] {
        assert!(run(&dir, &["new", file]).status.success());
    }
    for args in [
        ["set-morph", "target.formwright", "head-width", "700"],
        ["set-appearance", "target.formwright", "hair", "5"],
        ["set-joint", "target.formwright", "right-knee-bend", "450"],
        ["set-morph", "source.formwright", "head-width", "-500"],
        ["set-joint", "source.formwright", "head-pitch", "300"],
        ["set-joint", "source.formwright", "head-roll", "-250"],
    ] {
        assert!(run(&dir, &args).status.success());
    }
    let original = fs::read(dir.0.join("target.formwright")).unwrap();
    let source = fs::read(dir.0.join("source.formwright")).unwrap();
    assert!(
        !run(&dir, &["unknown", "target.formwright", "source.formwright"])
            .status
            .success()
    );
    fs::write(dir.0.join("target.formwright.lock"), b"busy").unwrap();
    assert!(
        !run(
            &dir,
            &["copy-pose", "target.formwright", "source.formwright"]
        )
        .status
        .success()
    );
    assert_eq!(fs::read(dir.0.join("target.formwright")).unwrap(), original);
    fs::remove_file(dir.0.join("target.formwright.lock")).unwrap();

    assert!(
        run(
            &dir,
            &["copy-pose", "target.formwright", "source.formwright"]
        )
        .status
        .success()
    );
    let changed = fs::read(dir.0.join("target.formwright")).unwrap();
    let mut expected =
        formwright_engine::Editor::new(formwright_engine::Character::decode(&original).unwrap());
    assert!(expected.copy_pose(&formwright_engine::Character::decode(&source).unwrap()));
    assert_eq!(changed, expected.character().encode());
    assert_eq!(fs::read(dir.0.join("source.formwright")).unwrap(), source);
    assert!(
        run(
            &dir,
            &["copy-pose", "target.formwright", "target.formwright"]
        )
        .status
        .success()
    );
    assert_eq!(fs::read(dir.0.join("target.formwright")).unwrap(), changed);
    fs::write(dir.0.join("bad.formwright"), b"not a canonical project").unwrap();
    for bad in ["bad.formwright", "missing.formwright"] {
        assert!(
            !run(&dir, &["copy-pose", "target.formwright", bad])
                .status
                .success()
        );
        assert_eq!(fs::read(dir.0.join("target.formwright")).unwrap(), changed);
    }
}

#[test]
fn copy_shape_cli_preserves_other_regions_and_fails_closed() {
    let dir = Scratch::new();
    for file in ["target.formwright", "source.formwright"] {
        assert!(run(&dir, &["new", file]).status.success());
    }
    for args in [
        ["set-morph", "target.formwright", "head-width", "700"],
        ["set-morph", "target.formwright", "height", "400"],
        ["set-morph", "target.formwright", "jaw-opening", "350"],
        ["set-appearance", "target.formwright", "hair", "5"],
        ["set-joint", "target.formwright", "head-roll", "250"],
        ["set-morph", "source.formwright", "head-width", "-500"],
        ["set-morph", "source.formwright", "height", "-300"],
        ["set-morph", "source.formwright", "jaw-opening", "-500"],
    ] {
        assert!(run(&dir, &args).status.success());
    }
    let initial = fs::read(dir.0.join("target.formwright")).unwrap();
    let source = fs::read(dir.0.join("source.formwright")).unwrap();
    let source_char = formwright_engine::Character::decode(&source).unwrap();
    let mut expected =
        formwright_engine::Editor::new(formwright_engine::Character::decode(&initial).unwrap());
    for (name, region) in [
        ("face", formwright_engine::ShapeRegion::Face),
        ("body", formwright_engine::ShapeRegion::Body),
    ] {
        assert!(expected.copy_shape(&source_char, region));
        assert!(
            run(
                &dir,
                &["copy-shape", "target.formwright", "source.formwright", name]
            )
            .status
            .success()
        );
        assert_eq!(
            fs::read(dir.0.join("target.formwright")).unwrap(),
            expected.character().encode()
        );
        assert_eq!(fs::read(dir.0.join("source.formwright")).unwrap(), source);
    }
    let after = expected.character().encode();
    for args in [
        [
            "copy-shape",
            "target.formwright",
            "source.formwright",
            "expression",
        ],
        [
            "copy-shape",
            "target.formwright",
            "missing.formwright",
            "body",
        ],
    ] {
        assert!(!run(&dir, &args).status.success());
        assert_eq!(fs::read(dir.0.join("target.formwright")).unwrap(), after);
    }
    assert!(
        run(
            &dir,
            &[
                "copy-shape",
                "target.formwright",
                "target.formwright",
                "face"
            ]
        )
        .status
        .success()
    );
    assert_eq!(fs::read(dir.0.join("target.formwright")).unwrap(), after);
}

#[test]
fn copy_expression_cli_preserves_shape_and_other_project_data() {
    use formwright_engine::{Appearance, Character, Joint, Morph};
    let dir = Scratch::new();
    for file in ["target.formwright", "source.formwright"] {
        assert!(run(&dir, &["new", file]).status.success());
    }
    for args in [
        ["set-morph", "target.formwright", "head-width", "700"],
        ["set-morph", "target.formwright", "height", "400"],
        ["set-morph", "target.formwright", "smile", "500"],
        ["set-appearance", "target.formwright", "hair", "5"],
        ["set-joint", "target.formwright", "head-roll", "250"],
        ["set-morph", "source.formwright", "head-width", "-500"],
        ["set-morph", "source.formwright", "height", "-300"],
        ["set-morph", "source.formwright", "jaw-opening", "350"],
        ["set-morph", "source.formwright", "lid-closure", "600"],
    ] {
        assert!(run(&dir, &args).status.success());
    }
    let target_path = dir.0.join("target.formwright");
    let source_path = dir.0.join("source.formwright");
    let before = Character::decode(&fs::read(&target_path).unwrap()).unwrap();
    let source_bytes = fs::read(&source_path).unwrap();
    let source = Character::decode(&source_bytes).unwrap();
    assert!(
        run(
            &dir,
            &["copy-expression", "target.formwright", "source.formwright"]
        )
        .status
        .success()
    );
    let bytes = fs::read(&target_path).unwrap();
    let after = Character::decode(&bytes).unwrap();
    for field in Morph::ALL {
        let from = if matches!(field, Morph::Smile | Morph::JawOpening | Morph::LidClosure) {
            &source
        } else {
            &before
        };
        assert_eq!(after.morph(field), from.morph(field));
    }
    for field in Joint::ALL {
        assert_eq!(after.joint(field), before.joint(field));
    }
    for field in Appearance::ALL {
        assert_eq!(after.appearance(field), before.appearance(field));
    }
    assert_eq!(fs::read(&source_path).unwrap(), source_bytes);
    for src in ["target.formwright", "source.formwright"] {
        assert!(
            run(&dir, &["copy-expression", "target.formwright", src])
                .status
                .success()
        );
        assert_eq!(fs::read(&target_path).unwrap(), bytes);
    }
    fs::write(dir.0.join("invalid.formwright"), b"invalid").unwrap();
    for src in ["missing.formwright", "invalid.formwright"] {
        assert!(
            !run(&dir, &["copy-expression", "target.formwright", src])
                .status
                .success()
        );
        assert_eq!(fs::read(&target_path).unwrap(), bytes);
    }
}
