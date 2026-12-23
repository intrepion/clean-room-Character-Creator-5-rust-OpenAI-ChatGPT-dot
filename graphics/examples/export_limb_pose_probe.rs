//! Deterministic combined knee/hip and shoulder/elbow pose diagnostics.
use formwright_engine::{Appearance, Command, Editor, Joint, Morph};
use formwright_geometry::{character_glb, rigged_character_glb};
use std::{fs, path::PathBuf};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("new output directory required")?,
    );
    fs::create_dir(&out)?;
    for outfit in 0..3 {
        for (side, hip, knee, shoulder, elbow) in [
            (
                "left",
                Joint::LeftHipFlex,
                Joint::LeftKneeBend,
                Joint::LeftArmRaise,
                Joint::LeftElbowBend,
            ),
            (
                "right",
                Joint::RightHipFlex,
                Joint::RightKneeBend,
                Joint::RightArmRaise,
                Joint::RightElbowBend,
            ),
        ] {
            for height in [0, 300] {
                for angle in [600, 950] {
                    let mut editor = Editor::default();
                    editor.apply(Command::SetAppearance(Appearance::Outfit, outfit))?;
                    editor.apply(Command::SetMorph(Morph::Height, height))?;
                    editor.apply(Command::SetJoint(hip, 300))?;
                    editor.apply(Command::SetJoint(knee, angle))?;
                    write(
                        &out,
                        &editor,
                        &format!("leg-{outfit}-{side}-{height}-{angle}"),
                    )?;
                }
            }
            for angle in [450, 750] {
                let mut editor = Editor::default();
                editor.apply(Command::SetAppearance(Appearance::Outfit, outfit))?;
                editor.apply(Command::SetJoint(shoulder, angle))?;
                editor.apply(Command::SetJoint(elbow, 600))?;
                write(&out, &editor, &format!("arm-{outfit}-{side}-{angle}"))?;
            }
        }
    }
    Ok(())
}
fn write(out: &std::path::Path, e: &Editor, name: &str) -> Result<(), Box<dyn std::error::Error>> {
    let c = e.character();
    fs::write(out.join(format!("{name}.formwright")), c.encode())?;
    fs::write(
        out.join(format!("{name}.glb")),
        character_glb(c).ok_or("invalid static")?,
    )?;
    fs::write(
        out.join(format!("{name}-rigged.glb")),
        rigged_character_glb(c).ok_or("invalid rig")?,
    )?;
    Ok(())
}
