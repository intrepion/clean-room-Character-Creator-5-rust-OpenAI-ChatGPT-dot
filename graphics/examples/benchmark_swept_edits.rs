//! Reproducible CPU-only scene rebuild workload on the two swept hairstyles.
use formwright_engine::{Appearance, Command, Editor, Joint, Morph};
use formwright_geometry::character_scene;
use std::{hint::black_box, time::Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for style in [1, 2] {
        let mut editor = Editor::default();
        editor.apply(Command::SetAppearance(Appearance::Hair, style))?;
        for i in 0..140 {
            editor.apply(Command::SetMorph(Morph::Height, ((i % 4) + 1) * 10))?;
            editor.apply(Command::SetJoint(Joint::LeftElbowBend, ((i % 5) + 1) * 90))?;
            let start = Instant::now();
            let scene = black_box(character_scene(editor.character()).ok_or("scene")?);
            let elapsed = start.elapsed().as_nanos();
            if i >= 20 {
                println!("{style},{elapsed}");
            }
            drop(scene);
        }
    }
    Ok(())
}
