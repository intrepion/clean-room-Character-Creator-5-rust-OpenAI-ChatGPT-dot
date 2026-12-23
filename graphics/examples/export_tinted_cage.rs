use formwright_geometry::tinted_body_glb;
use std::{fs::OpenOptions, io::Write, path::Path};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [project, output] = args.as_slice() else {
        return Err(
            "usage: export_tinted_cage INPUT.formwright OUTPUT.glb (will not overwrite)".into(),
        );
    };
    let character = formwright_storage::load(Path::new(project))?;
    let bytes = tinted_body_glb(&character);
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    println!("Exported {} bytes", bytes.len());
    Ok(())
}
