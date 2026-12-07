use std::io;
use std::path::{Path, PathBuf};

use rp_core::AtomicWriteError;

/// Why a JSON configuration file could not be read, parsed or written.
///
/// Each variant names the file it happened at, and none of them stands for
/// "there is no configuration": a caller that gets an `Err` knows the
/// file's contents are unknown and must not treat them as empty.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ConfigError {
    /// The file could not be read: it is missing, unreadable, or is not a
    /// file. Use [`ConfigError::is_missing`] to tell a file that is not
    /// there from one that is there and cannot be read.
    #[error("cannot read {}: {error}", path.display())]
    Read {
        /// The file that could not be read.
        path: PathBuf,
        /// What the operating system said.
        #[source]
        error: io::Error,
    },
    /// The file was read, and its bytes are not JSON of the requested
    /// shape. The file is left untouched.
    #[error("cannot parse {} as JSON: {error}", path.display())]
    Parse {
        /// The file that could not be parsed.
        path: PathBuf,
        /// Where and why the JSON stopped making sense.
        #[source]
        error: serde_json::Error,
    },
    /// The value could not be turned into JSON, so nothing was written.
    #[error("cannot encode JSON for {}: {error}", path.display())]
    Encode {
        /// The file that was to be written.
        path: PathBuf,
        /// What serde_json refused to encode.
        #[source]
        error: serde_json::Error,
    },
    /// The encoded JSON could not be put in place. The previous file, if
    /// any, is still there.
    #[error("cannot write {}: {error}", path.display())]
    Write {
        /// The file that could not be replaced.
        path: PathBuf,
        /// What the atomic write said.
        #[source]
        error: AtomicWriteError,
    },
}

impl ConfigError {
    /// The file the failure is about.
    #[must_use]
    pub fn path(&self) -> &Path {
        match self {
            Self::Read { path, .. }
            | Self::Parse { path, .. }
            | Self::Encode { path, .. }
            | Self::Write { path, .. } => path,
        }
    }

    /// Whether the file is simply not there.
    ///
    /// This is the one read failure a caller may answer with a default,
    /// and only when it means "not set up yet". A file that exists and
    /// cannot be read, and a file that is not valid JSON, are not missing
    /// and never fall back.
    #[must_use]
    pub fn is_missing(&self) -> bool {
        matches!(self, Self::Read { error, .. } if error.kind() == io::ErrorKind::NotFound)
    }
}
