use formwright_engine::Morph;
use formwright_geometry::body_morph_glb;
use std::{fs::OpenOptions, io::Write, path::Path};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [project, field, output] = args.as_slice() else {
        return Err("usage: export_cage_morph INPUT.formwright FIELD OUTPUT.glb (e.g. JawWidth; will not overwrite)".into());
    };
    let field = field.to_str().ok_or("field must be valid UTF-8")?;
    let field = Morph::ALL
        .into_iter()
        .find(|m| format!("{m:?}").eq_ignore_ascii_case(field))
        .ok_or("unknown morph field; use Rust names such as JawWidth or ThighGirth")?;
    let character = formwright_storage::load(Path::new(project))?;
    let bytes = body_morph_glb(&character, field).ok_or("rest cage topology mismatch")?;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    println!("Exported {} bytes", bytes.len());
    Ok(())
}
