//! Repeatable shape-edit workload and byte-for-byte export evidence.
use formwright_engine::{Appearance, Command, Editor, FacePreset, Joint, Morph, ProportionPreset};
use formwright_geometry::{
    character_glb, character_scene, expression_rigged_character_glb, rigged_character_glb,
};
use std::{fs, hint::black_box, path::PathBuf, time::Instant};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("output directory required")?,
    );
    fs::create_dir(&output)?;
    let mut editor = Editor::default();
    for i in 0..140 {
        editor.apply(Command::SetMorph(Morph::Height, ((i % 4) + 1) * 10))?;
        let t = Instant::now();
        let scene = black_box(character_scene(editor.character()).ok_or("scene")?);
        let elapsed = t.elapsed().as_nanos();
        if i >= 20 {
            println!("{elapsed}");
        }
        drop(scene);
    }
    for (i, preset) in ProportionPreset::ALL.into_iter().enumerate() {
        for (j, face) in FacePreset::ALL.into_iter().enumerate() {
            let mut e = Editor::default();
            e.apply_preset(preset);
            e.apply_face_preset(face);
            e.apply(Command::SetAppearance(
                Appearance::Outfit,
                ((i + j) % 3) as u8,
            ))?;
            e.apply(Command::SetAppearance(
                Appearance::Hair,
                ((i + j) % 4) as u8,
            ))?;
            if (i + j) % 2 == 1 {
                e.apply(Command::SetMorph(Morph::JawOpening, 600))?;
                e.apply(Command::SetJoint(Joint::LeftElbowBend, 450))?;
                e.apply(Command::SetJoint(Joint::RightKneeBend, 400))?;
            }
            let name = format!("{i}-{j}");
            let c = e.character();
            fs::write(output.join(format!("{name}.formwright")), c.encode())?;
            for (suffix, glb) in [
                ("static", character_glb(c)),
                ("rigged", rigged_character_glb(c)),
                ("expression", expression_rigged_character_glb(c)),
            ] {
                fs::write(
                    output.join(format!("{name}-{suffix}.glb")),
                    glb.ok_or("GLB export")?,
                )?;
            }
        }
    }
    Ok(())
}
