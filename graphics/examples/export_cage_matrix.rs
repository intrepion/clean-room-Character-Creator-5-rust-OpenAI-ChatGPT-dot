//! Reproducible combined body/face rest-cage fixtures for independent checks.
use formwright_engine::{Editor, FacePreset, ProportionPreset};
use formwright_geometry::body_glb;
use std::{fs, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("new output directory required")?,
    );
    fs::create_dir(&output)?;
    for (body, body_name) in ProportionPreset::ALL
        .into_iter()
        .zip(["balanced", "longline", "broad", "compact"])
    {
        for (face, face_name) in FacePreset::ALL
            .into_iter()
            .zip(["neutral", "soft", "angular", "narrow"])
        {
            let mut editor = Editor::default();
            editor.apply_preset(body);
            editor.apply_face_preset(face);
            let character = editor.character();
            let name = format!("{body_name}-{face_name}");
            fs::write(
                output.join(format!("{name}.formwright")),
                character.encode(),
            )?;
            fs::write(output.join(format!("{name}.glb")), body_glb(character))?;
        }
    }
    Ok(())
}
