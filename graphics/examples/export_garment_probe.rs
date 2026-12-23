//! Deterministic rest-pose outfit and body-preset samples.
use formwright_engine::{Appearance, Command, Editor, ProportionPreset};
use formwright_geometry::{character_glb, rigged_character_glb};
use std::{fs, path::PathBuf};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("new output directory required")?,
    );
    fs::create_dir(&out)?;
    for (preset, name) in ProportionPreset::ALL
        .into_iter()
        .zip(["balanced", "longline", "broad", "compact"])
    {
        for outfit in 0..Appearance::Outfit.count() {
            let mut e = Editor::default();
            e.apply_preset(preset);
            e.apply(Command::SetAppearance(Appearance::Outfit, outfit))?;
            let c = e.character();
            let label = format!("{name}-{outfit}");
            fs::write(out.join(format!("{label}.formwright")), c.encode())?;
            fs::write(
                out.join(format!("{label}.glb")),
                character_glb(c).ok_or("invalid static")?,
            )?;
            fs::write(
                out.join(format!("{label}-rigged.glb")),
                rigged_character_glb(c).ok_or("invalid rigged")?,
            )?;
        }
    }
    Ok(())
}
