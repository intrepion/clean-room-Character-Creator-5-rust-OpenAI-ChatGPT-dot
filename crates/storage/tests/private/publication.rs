use super::{Error, publish_new};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};
static NEXT: AtomicU64 = AtomicU64::new(0);
struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "formwright-publication-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
#[test]
fn hardlink_publication_handles_existing_destination_and_other_io_errors() {
    let scratch = Scratch::new();
    let staged = scratch.0.join("stage");
    let dest = scratch.0.join("destination");
    fs::write(&staged, b"candidate").unwrap();
    fs::write(&dest, b"existing independent writer").unwrap();
    // Reproduce the final hard-link collision, deterministic without a timing race.
    assert!(matches!(publish_new(&staged, &dest), Err(Error::Conflict)));
    assert_eq!(fs::read(&dest).unwrap(), b"existing independent writer");
    assert_eq!(fs::read(&staged).unwrap(), b"candidate");
    // Reproduce a different OS publication failure (missing parent).
    let missing = scratch.0.join("missing").join("destination");
    assert!(matches!(publish_new(&staged, &missing), Err(Error::Io(_))));
    assert!(!missing.exists());
    assert_eq!(fs::read(&dest).unwrap(), b"existing independent writer");
    let new = scratch.0.join("new");
    publish_new(&staged, &new).unwrap();
    assert_eq!(fs::read(&new).unwrap(), b"candidate");
}
