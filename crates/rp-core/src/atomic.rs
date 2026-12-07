use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use thiserror::Error;

static NEXT_TEMP_FILE: AtomicU64 = AtomicU64::new(0);

/// Atomically replaces a file using a temporary file in the same directory.
///
/// New files are private by default on Unix. Replacing an existing file keeps
/// its permissions. The parent directory must already exist; callers decide
/// when creating directories is appropriate.
pub fn atomic_write(
    path: impl AsRef<Path>,
    contents: impl AsRef<[u8]>,
) -> Result<(), AtomicWriteError> {
    let path = path.as_ref();
    let parent = path
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let file_name = path.file_name().ok_or_else(|| AtomicWriteError {
        path: path.to_path_buf(),
        source: io::Error::new(
            io::ErrorKind::InvalidInput,
            "the destination has no file name",
        ),
    })?;

    let previous_permissions = match fs::metadata(path) {
        Ok(metadata) => Some(metadata.permissions()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(source) => {
            return Err(AtomicWriteError {
                path: path.to_path_buf(),
                source,
            });
        }
    };

    let (temp_path, mut file) = create_temp_file(parent, file_name, path)?;
    let mut guard = RemoveTempOnDrop::new(temp_path.clone());

    let result = (|| -> io::Result<()> {
        file.write_all(contents.as_ref())?;
        file.sync_all()?;
        if let Some(permissions) = previous_permissions {
            fs::set_permissions(&temp_path, permissions)?;
            file.sync_all()?;
        }
        drop(file);
        fs::rename(&temp_path, path)?;
        sync_parent(parent)?;
        Ok(())
    })();

    match result {
        Ok(()) => {
            guard.1 = false;
            Ok(())
        }
        Err(source) => Err(AtomicWriteError {
            path: path.to_path_buf(),
            source,
        }),
    }
}

fn create_temp_file(
    parent: &Path,
    file_name: &std::ffi::OsStr,
    destination: &Path,
) -> Result<(PathBuf, File), AtomicWriteError> {
    for _ in 0..16 {
        let sequence = NEXT_TEMP_FILE.fetch_add(1, Ordering::Relaxed);
        let temp_name = format!(
            ".{}.{}.{}.tmp",
            file_name.to_string_lossy(),
            std::process::id(),
            sequence
        );
        let temp_path = parent.join(temp_name);
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        match options.open(&temp_path) {
            Ok(file) => return Ok((temp_path, file)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(source) => {
                return Err(AtomicWriteError {
                    path: destination.to_path_buf(),
                    source,
                });
            }
        }
    }

    Err(AtomicWriteError {
        path: destination.to_path_buf(),
        source: io::Error::new(
            io::ErrorKind::AlreadyExists,
            "could not allocate a unique temporary file",
        ),
    })
}

#[cfg(unix)]
fn sync_parent(parent: &Path) -> io::Result<()> {
    File::open(parent)?.sync_all()
}

#[cfg(not(unix))]
fn sync_parent(_parent: &Path) -> io::Result<()> {
    Ok(())
}

struct RemoveTempOnDrop(PathBuf, bool);

impl RemoveTempOnDrop {
    fn new(path: PathBuf) -> Self {
        Self(path, true)
    }
}

impl Drop for RemoveTempOnDrop {
    fn drop(&mut self) {
        if self.1 {
            let _ = fs::remove_file(&self.0);
        }
    }
}

/// An atomic file replacement failure with its intended destination.
#[derive(Debug, Error)]
#[error("could not atomically write {path}: {source}")]
pub struct AtomicWriteError {
    path: PathBuf,
    #[source]
    source: io::Error,
}

impl AtomicWriteError {
    /// Returns the destination whose replacement failed.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_and_replaces_a_file() {
        let temp = tempfile::tempdir().expect("tempdir");
        let path = temp.path().join("settings.json");

        atomic_write(&path, b"{\"port\":3426}").expect("initial write");
        atomic_write(&path, b"{\"port\":3427}").expect("replacement");

        assert_eq!(fs::read(&path).expect("read result"), b"{\"port\":3427}");
        let leftovers = fs::read_dir(temp.path())
            .expect("list tempdir")
            .filter(|entry| entry.as_ref().expect("entry").file_name() != "settings.json")
            .count();
        assert_eq!(leftovers, 0, "temporary files must not survive success");
    }

    #[test]
    fn missing_parent_preserves_an_existing_file_elsewhere() {
        let temp = tempfile::tempdir().expect("tempdir");
        let existing = temp.path().join("existing");
        fs::write(&existing, b"old").expect("fixture");
        let missing = temp.path().join("missing/new");

        atomic_write(&missing, b"new").expect_err("missing parent must fail");

        assert_eq!(fs::read(existing).expect("existing file"), b"old");
        assert!(!missing.exists());
    }

    #[test]
    fn concurrent_writers_leave_one_complete_value() {
        let temp = tempfile::tempdir().expect("tempdir");
        let path = std::sync::Arc::new(temp.path().join("shared"));
        let mut writers = Vec::new();
        for index in 0..8 {
            let path = std::sync::Arc::clone(&path);
            writers.push(std::thread::spawn(move || {
                let value = format!("writer-{index:02}");
                atomic_write(path.as_ref(), &value).expect("concurrent write");
            }));
        }
        for writer in writers {
            writer.join().expect("writer thread");
        }

        let result = fs::read_to_string(path.as_ref()).expect("read final value");
        assert_eq!(result.len(), "writer-00".len());
        assert!(result.starts_with("writer-"));
    }

    #[cfg(unix)]
    #[test]
    fn new_files_are_private_by_default() {
        use std::os::unix::fs::PermissionsExt;

        let temp = tempfile::tempdir().expect("tempdir");
        let path = temp.path().join("settings.json");

        atomic_write(&path, b"secret").expect("create private file");

        let mode = fs::metadata(path).expect("metadata").permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }

    #[cfg(unix)]
    #[test]
    fn replacement_keeps_existing_permissions() {
        use std::os::unix::fs::PermissionsExt;

        let temp = tempfile::tempdir().expect("tempdir");
        let path = temp.path().join("providers.json");
        fs::write(&path, b"old").expect("fixture");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).expect("set permissions");

        atomic_write(&path, b"new").expect("replace");

        let mode = fs::metadata(path).expect("metadata").permissions().mode() & 0o777;
        assert_eq!(mode, 0o640);
    }
}
