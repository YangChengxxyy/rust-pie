//! JSON configuration files for rust-pie.
//!
//! Every settings, provider and profile file is read and written through
//! this crate, so the failure rules are the same everywhere:
//!
//! * A file that cannot be read and a file that is not valid JSON are
//!   different errors ([`ConfigError::Read`] and [`ConfigError::Parse`]),
//!   and both carry the path. Neither is ever reported as an empty or
//!   default configuration: an `Err` means the file's contents are
//!   unknown, and the caller decides whether that is fatal.
//! * A write replaces the file atomically through [`rp_core::atomic_write`],
//!   so a reader never sees a half-written configuration and a failed
//!   write leaves the previous file in place.
//! * The JSON written is pretty-printed and ends with a newline.
//!
//! Reading and writing are generic over the value type. A caller that must
//! keep fields it does not know yet (a newer version's settings, a plugin's
//! own keys) reads into [`serde_json::Value`] and writes that back; a caller
//! with a fixed shape reads into its own type.
//!
//! ```
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let dir = tempfile::tempdir()?;
//! let path = dir.path().join("settings.json");
//!
//! rp_config::write_json(&path, &serde_json::json!({"port": 3426}))?;
//! let settings: serde_json::Value = rp_config::read_json(&path)?;
//!
//! assert_eq!(settings["port"], 3426);
//! # Ok(())
//! # }
//! ```

mod error;
mod json_file;

pub use error::ConfigError;
pub use json_file::{read_json, write_json};
