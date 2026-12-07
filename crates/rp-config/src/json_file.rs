use std::fs;
use std::path::Path;

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::error::ConfigError;

/// Reads the JSON file at `path` into a `T`.
///
/// A missing file, a file that cannot be read and a file that is not JSON
/// are separate errors ([`ConfigError::Read`], [`ConfigError::Parse`]), all
/// naming `path`. There is no default: when this returns `Err`, nothing is
/// known about the file's contents, and a caller that needs "not set up
/// yet" to mean an empty configuration must ask [`ConfigError::is_missing`]
/// itself.
///
/// Read into [`serde_json::Value`] to keep every field in the file,
/// including ones this build does not know.
pub fn read_json<T: DeserializeOwned>(path: impl AsRef<Path>) -> Result<T, ConfigError> {
    let path = path.as_ref();
    let bytes = fs::read(path).map_err(|error| ConfigError::Read {
        path: path.to_path_buf(),
        error,
    })?;
    serde_json::from_slice(&bytes).map_err(|error| ConfigError::Parse {
        path: path.to_path_buf(),
        error,
    })
}

/// Writes `value` to the file at `path` as pretty-printed JSON with a
/// trailing newline.
///
/// The file is replaced atomically: the bytes go to a temporary file in the
/// same directory, are flushed to disk, and are then renamed over `path`, so
/// a reader sees either the old file or the new one, and a failure leaves
/// the old file as it was. The directory holding `path` must already exist;
/// creating it is the caller's decision.
///
/// A value that cannot be encoded fails with [`ConfigError::Encode`] before
/// anything is touched.
pub fn write_json<T: Serialize + ?Sized>(
    path: impl AsRef<Path>,
    value: &T,
) -> Result<(), ConfigError> {
    let path = path.as_ref();
    let mut bytes = serde_json::to_vec_pretty(value).map_err(|error| ConfigError::Encode {
        path: path.to_path_buf(),
        error,
    })?;
    bytes.push(b'\n');
    rp_core::atomic_write(path, &bytes).map_err(|error| ConfigError::Write {
        path: path.to_path_buf(),
        error,
    })
}
