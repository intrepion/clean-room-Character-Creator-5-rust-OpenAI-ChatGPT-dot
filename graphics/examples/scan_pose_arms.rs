//! Strict collision diagnostic input for authoring a conservative inspection pose.
use formwright_engine::{Appearance, Command, Editor, Joint, ProportionPreset};
use formwright_geometry::character_glb;
use std::{fs, path::PathBuf};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let out = PathBuf::from(args.next().ok_or("new output directory required")?);
    let angles = args
        .map(|s| s.to_string_lossy().parse::<i16>())
        .collect::<Result<Vec<_>, _>>()?;
    fs::create_dir(&out)?;
    for (shape_idx, shape) in ProportionPreset::ALL.into_iter().enumerate() {
        for outfit in 0..Appearance::Outfit.count() {
            let mut e = Editor::default();
            e.apply_preset(shape);
            e.apply(Command::SetAppearance(Appearance::Outfit, outfit))?;
            for angle in &angles {
                for (joint, value) in [
                    (Joint::LeftArmRaise, *angle),
                    (Joint::RightArmRaise, *angle),
                    (Joint::LeftElbowBend, 100),
                    (Joint::RightElbowBend, 100),
                    (Joint::LeftHipAbduction, 100),
                    (Joint::RightHipAbduction, 100),
                ] {
                    e.apply(Command::SetJoint(joint, value))?;
                }
                fs::write(
                    out.join(format!("{shape_idx}-{outfit}-{angle}.glb")),
                    character_glb(e.character()).ok_or("static GLB")?,
                )?;
            }
        }
    }
    Ok(())
}
