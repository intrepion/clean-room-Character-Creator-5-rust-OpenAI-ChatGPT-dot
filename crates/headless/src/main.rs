use formwright_engine::{Appearance, Character, Command, Editor, Joint, Morph};
use formwright_storage::{load, save};
use std::{
    error::Error,
    fs::File,
    io::{self, Read},
    path::Path,
    process::ExitCode,
};

const MORPHS: [&str; 25] = [
    "height",
    "shoulder-width",
    "waist-width",
    "hip-width",
    "head-width",
    "jaw-width",
    "nose-width",
    "eye-spacing",
    "brow-height",
    "chin-depth",
    "body-mass",
    "leg-length",
    "nose-projection",
    "mouth-width",
    "ear-projection",
    "eye-opening",
    "smile",
    "lip-fullness",
    "arm-length",
    "chest-depth",
    "jaw-opening",
    "lid-closure",
    "neck-width",
    "upper-arm-girth",
    "thigh-girth",
];
const JOINTS: [&str; 27] = [
    "head-yaw",
    "left-arm-raise",
    "right-arm-raise",
    "left-elbow-bend",
    "right-elbow-bend",
    "spine-yaw",
    "left-hip-flex",
    "right-hip-flex",
    "left-knee-bend",
    "right-knee-bend",
    "left-wrist-flex",
    "right-wrist-flex",
    "left-ankle-flex",
    "right-ankle-flex",
    "spine-bend",
    "left-finger-curl",
    "right-finger-curl",
    "left-thumb-curl",
    "right-thumb-curl",
    "eye-yaw",
    "eye-pitch",
    "left-forearm-twist",
    "right-forearm-twist",
    "left-hip-abduction",
    "right-hip-abduction",
    "head-pitch",
    "head-roll",
];
const APPEARANCES: [&str; 7] = [
    "skin",
    "eyes",
    "hair",
    "outfit",
    "hair-color",
    "top-color",
    "bottom-color",
];
fn command(kind: &str, name: &str, value: &str) -> Result<Command, Box<dyn Error>> {
    match kind {
        "morph" => Ok(Command::SetMorph(
            Morph::ALL[MORPHS
                .iter()
                .position(|x| *x == name)
                .ok_or("unknown morph")?],
            value.parse()?,
        )),
        "joint" => Ok(Command::SetJoint(
            Joint::ALL[JOINTS
                .iter()
                .position(|x| *x == name)
                .ok_or("unknown joint")?],
            value.parse()?,
        )),
        "appearance" => Ok(Command::SetAppearance(
            Appearance::ALL[APPEARANCES
                .iter()
                .position(|x| *x == name)
                .ok_or("unknown appearance")?],
            value.parse()?,
        )),
        _ => Err("unknown command type".into()),
    }
}
fn inspect(character: &Character) {
    println!("fingerprint={:016x}", character.fingerprint());
    for (name, field) in MORPHS.iter().zip(Morph::ALL) {
        println!("{name}={}", character.morph(field));
    }
    for (name, field) in JOINTS.iter().zip(Joint::ALL) {
        println!("{name}={}", character.joint(field));
    }
    for (name, field) in APPEARANCES.iter().zip(Appearance::ALL) {
        println!("{name}={}", character.appearance(field));
    }
}
fn replay(path: &Path) -> Result<(), Box<dyn Error>> {
    const LIMIT: usize = 64 * 1024;
    let mut text = String::new();
    File::open(path)?
        .take((LIMIT + 1) as u64)
        .read_to_string(&mut text)?;
    if text.len() > LIMIT {
        return Err("replay exceeds 64 KiB".into());
    }
    let mut lines = text.lines();
    let version = match lines.next() {
        Some("formwright-replay 1 default") => 1,
        Some("formwright-replay 2 default") => 2,
        Some("formwright-replay 3 default") => 3,
        Some("formwright-replay 4 default") => 4,
        Some("formwright-replay 5 default") => 5,
        Some("formwright-replay 6 default") => 6,
        Some("formwright-replay 7 default") => 7,
        Some("formwright-replay 8 default") => 8,
        Some("formwright-replay 9 default") => 9,
        Some("formwright-replay 10 default") => 10,
        Some("formwright-replay 11 default") => 11,
        Some("formwright-replay 12 default") => 12,
        Some("formwright-replay 13 default") => 13,
        Some("formwright-replay 14 default") => 14,
        Some("formwright-replay 15 default") => 15,
        Some("formwright-replay 16 default") => 16,
        Some("formwright-replay 17 default") => 17,
        Some("formwright-replay 18 default") => 18,
        Some("formwright-replay 19 default") => 19,
        Some("formwright-replay 20 default") => 20,
        Some("formwright-replay 21 default") => 21,
        Some("formwright-replay 22 default") => 22,
        Some("formwright-replay 23 default") => 23,
        Some("formwright-replay 24 default") => 24,
        _ => return Err("unsupported replay header or initial state".into()),
    };
    let mut editor = Editor::default();
    for (i, line) in lines.enumerate() {
        let mut fields = line.split_whitespace();
        match (fields.next(), fields.next(), fields.next(), fields.next()) {
            (Some(kind), Some(name), Some(value), None) => {
                if kind == "joint" && version < 2 {
                    return Err("pose commands require replay version 2".into());
                }
                let cmd = command(kind, name, value)?;
                if matches!(cmd,Command::SetJoint(j,_) if j as usize>=5 && version<3) {
                    return Err("lower body and spine require replay version 3".into());
                }
                if matches!(cmd,Command::SetJoint(j,_) if j as usize>=10 && version<4) {
                    return Err("distal and spine bend require replay version 4".into());
                }
                if matches!(cmd,Command::SetJoint(j,_) if j as usize>=15 && version<5) {
                    return Err("finger poses require replay version 5".into());
                }
                if matches!(cmd,Command::SetMorph(m,_) if m as usize>=12 && version<6) {
                    return Err("extended face morphs require replay version 6".into());
                }
                if matches!(cmd,Command::SetMorph(Morph::Smile,_) if version<7) {
                    return Err("smile expression requires replay version 7".into());
                }
                if matches!(cmd,Command::SetAppearance(Appearance::HairColor,_) if version<8) {
                    return Err("hair color override requires replay version 8".into());
                }
                if matches!(cmd,Command::SetMorph(Morph::LipFullness,_) if version<9) {
                    return Err("lip fullness requires replay version 9".into());
                }
                if matches!(cmd,Command::SetMorph(Morph::ArmLength,_) if version<10) {
                    return Err("arm length requires replay version 10".into());
                }
                if matches!(cmd,Command::SetMorph(Morph::ChestDepth,_) if version<11) {
                    return Err("chest depth requires replay version 11".into());
                }
                if matches!(cmd,Command::SetAppearance(Appearance::TopColor | Appearance::BottomColor,_) if version<12)
                {
                    return Err("garment color override requires replay version 12".into());
                }
                if matches!(cmd,Command::SetMorph(Morph::JawOpening,_) if version<13) {
                    return Err("jaw opening requires replay version 13".into());
                }
                if matches!(cmd,Command::SetJoint(Joint::EyeYaw | Joint::EyePitch,_) if version<14)
                {
                    return Err("eye gaze requires replay version 14".into());
                }
                if matches!(cmd,Command::SetMorph(Morph::LidClosure,_) if version<15) {
                    return Err("lid closure requires replay version 15".into());
                }
                if matches!(cmd,Command::SetMorph(Morph::NeckWidth,_) if version<16) {
                    return Err("neck width requires replay version 16".into());
                }
                if matches!(cmd,Command::SetMorph(Morph::UpperArmGirth,_) if version<17) {
                    return Err("upper arm girth requires replay version 17".into());
                }
                if matches!(cmd,Command::SetJoint(Joint::LeftForearmTwist | Joint::RightForearmTwist,_) if version<18)
                {
                    return Err("forearm twist requires replay version 18".into());
                }
                if matches!(cmd,Command::SetJoint(Joint::LeftHipAbduction | Joint::RightHipAbduction,_) if version<19)
                {
                    return Err("hip abduction requires replay version 19".into());
                }
                if matches!(cmd, Command::SetMorph(Morph::ThighGirth, _) if version < 20) {
                    return Err("thigh girth requires replay version 20".into());
                }
                if matches!(cmd, Command::SetAppearance(Appearance::Hair, 4) if version < 21) {
                    return Err("coiled crop requires replay version 21".into());
                }
                if matches!(cmd, Command::SetAppearance(Appearance::Hair, 5) if version < 22) {
                    return Err("longer bob requires replay version 22".into());
                }
                if matches!(cmd, Command::SetJoint(Joint::HeadPitch, _) if version < 23) {
                    return Err("head pitch requires replay version 23".into());
                }
                if matches!(cmd, Command::SetJoint(Joint::HeadRoll, _) if version < 24) {
                    return Err("head roll requires replay version 24".into());
                }
                editor.apply(cmd)?;
                println!("{} {:016x}", i + 1, editor.character().fingerprint());
            }
            _ => return Err(format!("malformed command at line {}", i + 1).into()),
        }
    }
    Ok(())
}
fn run(args: &[String]) -> Result<(), Box<dyn Error>> {
    match args {
        [action, file] if action == "new" => save(Path::new(file), None, &Character::default())?,
        [action, file] if action == "inspect" => inspect(&load(Path::new(file))?),
        [action, file] if action == "replay" => replay(Path::new(file))?,
        [action, file, source] if action == "copy-expression" => {
            let path = Path::new(file);
            let original = load(path)?;
            let source = load(Path::new(source))?;
            let mut editor = Editor::new(original.clone());
            if editor.copy_expression(&source) {
                save(path, Some(&original), editor.character())?;
            }
        }
        [action, file, source] if action == "copy-pose" => {
            let path = Path::new(file);
            let original = load(path)?;
            let source = load(Path::new(source))?;
            let mut editor = Editor::new(original.clone());
            if editor.copy_pose(&source) {
                save(path, Some(&original), editor.character())?;
            }
        }
        [action, file, source, region] if action == "copy-shape" => {
            let region = match region.as_str() {
                "body" => formwright_engine::ShapeRegion::Body,
                "face" => formwright_engine::ShapeRegion::Face,
                _ => return Err("copy-shape region must be body or face".into()),
            };
            let path = Path::new(file);
            let original = load(path)?;
            let source = load(Path::new(source))?;
            let mut editor = Editor::new(original.clone());
            if editor.copy_shape(&source, region) {
                save(path, Some(&original), editor.character())?;
            }
        }
        [action, file, field, value] if action == "set-morph" || action == "set-appearance" || action=="set-joint" => {
            let path = Path::new(file); let original = load(path)?; let mut editor = Editor::new(original.clone());
            editor.apply(command(action.trim_start_matches("set-"), field, value)?)?;
            save(path, Some(&original), editor.character())?;
        }
        _ => return Err(io::Error::new(io::ErrorKind::InvalidInput,"usage: formwright-headless new|inspect|replay FILE or copy-pose|copy-expression TARGET SOURCE or copy-shape TARGET SOURCE body|face or set-morph|set-appearance|set-joint FILE FIELD VALUE").into()),
    }
    Ok(())
}
fn main() -> ExitCode {
    // Explicitly reject non-UTF-8 arguments instead of panicking or changing paths.
    let args = std::env::args_os()
        .skip(1)
        .map(|a| a.into_string().map_err(|_| "arguments must be UTF-8"))
        .collect::<Result<Vec<_>, _>>();
    match args
        .map_err(|e| -> Box<dyn Error> { e.into() })
        .and_then(|a| run(&a))
    {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
