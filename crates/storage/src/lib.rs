//! Explicit optimistic-concurrency saves with a cooperative per-project lock.
use formwright_engine::{Character, PROJECT_BYTES};
use std::{
    fmt,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    InvalidFile,
    Conflict,
    Busy,
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "{e}"),
            Self::InvalidFile => f.write_str("invalid or unsupported project"),
            Self::Conflict => f.write_str("project changed; save a separate copy"),
            Self::Busy => f.write_str("project locked by another writer"),
        }
    }
}
impl std::error::Error for Error {}
impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

pub fn load(path: &Path) -> Result<Character, Error> {
    let mut bytes = Vec::with_capacity(PROJECT_BYTES + 1);
    File::open(path)?
        .take((PROJECT_BYTES + 1) as u64)
        .read_to_end(&mut bytes)?;
    Character::decode(&bytes).map_err(|_| Error::InvalidFile)
}
fn appended(path: &Path, suffix: &str) -> PathBuf {
    let mut value = path.as_os_str().to_os_string();
    value.push(suffix);
    PathBuf::from(value)
}
struct RemoveOnDrop(PathBuf);
impl Drop for RemoveOnDrop {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}
static NEXT: AtomicU64 = AtomicU64::new(0);
fn check_expected(path: &Path, expected: Option<&Character>) -> Result<(), Error> {
    match (load(path), expected) {
        (Ok(current), Some(old)) if current == *old => Ok(()),
        (Err(Error::Io(error)), None) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        (Err(Error::InvalidFile), _) => Err(Error::InvalidFile),
        (Err(Error::Io(error)), _) if error.kind() != io::ErrorKind::NotFound => {
            Err(Error::Io(error))
        }
        _ => Err(Error::Conflict),
    }
}
/// `expected = None` creates a new file only. Updates require the exact
/// previously loaded canonical state. Cooperating writers serialize on a lock.
/// Failed validation, staging, or publication never replaces the prior file.
pub fn save(path: &Path, expected: Option<&Character>, character: &Character) -> Result<(), Error> {
    let lock_path = appended(path, ".lock");
    let lock = match OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&lock_path)
    {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => return Err(Error::Busy),
        Err(error) => return Err(error.into()),
    };
    // Close before cleanup (required on Windows); the lock's existence is the guard.
    drop(lock);
    let _lock = RemoveOnDrop(lock_path);
    check_expected(path, expected)?;
    let staging_path = appended(
        path,
        &format!(
            ".{}-{}.tmp",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ),
    );
    let mut staging = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&staging_path)?;
    let _staging = RemoveOnDrop(staging_path.clone());
    let result = staging
        .write_all(&character.encode())
        .and_then(|()| staging.sync_all());
    drop(staging);
    result?;
    check_expected(path, expected)?;
    if expected.is_none() {
        publish_new(&staging_path, path)
    } else {
        fs::rename(&staging_path, path)?;
        Ok(())
    }
}

// Atomic create-if-absent; never overwrite a destination created during staging.
fn publish_new(staging: &Path, destination: &Path) -> Result<(), Error> {
    match fs::hard_link(staging, destination) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Err(Error::Conflict),
        Err(error) => Err(error.into()),
    }
}

#[cfg(test)]
#[path = "../tests/private/publication.rs"]
mod publication_tests;
