//! Original pose starting-point static/rigged verification fixtures.
use formwright_engine::{Appearance, Command, Editor, PosePreset};
use formwright_geometry::{character_glb, rigged_character_glb};
use std::{fs, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("new output directory required")?,
    );
    fs::create_dir(&out)?;
    for outfit in 0..Appearance::Outfit.count() {
        let mut editor = Editor::default();
        editor.apply(Command::SetAppearance(Appearance::Outfit, outfit))?;
        for preset in PosePreset::ALL {
            editor.apply_pose_preset(preset);
            let c = editor.character();
            let name = format!("{outfit}-{}", preset as u8);
            fs::write(out.join(format!("{name}.formwright")), c.encode())?;
            fs::write(
                out.join(format!("{name}.glb")),
                character_glb(c).ok_or("static GLB")?,
            )?;
            fs::write(
                out.join(format!("{name}-rigged.glb")),
                rigged_character_glb(c).ok_or("rigged GLB")?,
            )?;
        }
    }
    Ok(())
}
