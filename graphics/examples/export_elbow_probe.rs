use formwright_engine::{Command, Editor, Joint, Morph};
use formwright_geometry::{character_glb, rigged_character_glb};
use std::{fs, path::PathBuf};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("new output directory required")?,
    );
    fs::create_dir(&out)?;
    for height in [0, 300] {
        for angle in [0, 300, 450, 600, 750, 950] {
            for (side, joint) in [
                ("left", Joint::LeftElbowBend),
                ("right", Joint::RightElbowBend),
            ] {
                let mut editor = Editor::default();
                editor.apply(Command::SetMorph(Morph::Height, height))?;
                editor.apply(Command::SetJoint(joint, angle))?;
                let name = format!("{side}-{height}-{angle}");
                fs::write(
                    out.join(format!("{name}.formwright")),
                    editor.character().encode(),
                )?;
                fs::write(
                    out.join(format!("{name}.glb")),
                    character_glb(editor.character()).ok_or("invalid static")?,
                )?;
                fs::write(
                    out.join(format!("{name}-rigged.glb")),
                    rigged_character_glb(editor.character()).ok_or("invalid rig")?,
                )?;
            }
        }
    }
    Ok(())
}
