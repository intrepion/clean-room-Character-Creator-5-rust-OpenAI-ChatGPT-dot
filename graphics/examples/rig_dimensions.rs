//! Read-only millimetre measurements from the same pivots as the exported rig.
use std::path::Path;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [project] = args.as_slice() else {
        return Err("rig_dimensions PROJECT.formwright".into());
    };
    let c = formwright_storage::load(Path::new(project))?;
    let [s, h, a, l] = formwright_geometry::rig_dimensions_mm(&c);
    println!("[{s},{h},{a},{l}]");
    Ok(())
}
