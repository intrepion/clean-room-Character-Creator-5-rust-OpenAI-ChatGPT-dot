//! Produce fresh neutral-pose starting-shape evidence for independent GLB inspection.
use formwright_engine::{Editor, ProportionPreset};
use formwright_geometry::{character_glb, rigged_character_glb};
use std::{fs, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("output directory required")?,
    );
    fs::create_dir(&output)?;
    for (preset, name) in ProportionPreset::ALL
        .into_iter()
        .zip(["balanced", "longline", "broad", "compact"])
    {
        let mut model = Editor::default();
        model.apply_preset(preset);
        let c = model.character();
        fs::write(output.join(format!("{name}.formwright")), c.encode())?;
        fs::write(
            output.join(format!("{name}.glb")),
            character_glb(c).ok_or("invalid preset geometry")?,
        )?;
        fs::write(
            output.join(format!("{name}-rigged.glb")),
            rigged_character_glb(c).ok_or("invalid rigged preset")?,
        )?;
    }
    Ok(())
}
