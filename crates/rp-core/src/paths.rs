use std::env;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use directories::ProjectDirs;
use serde::Serialize;
use thiserror::Error;

/// Overrides the directory containing rust-pie's persistent configuration.
pub const CONFIG_DIR_ENV: &str = "RUST_PIE_CONFIG_DIR";
/// Overrides the directory containing replaceable rust-pie caches.
pub const CACHE_DIR_ENV: &str = "RUST_PIE_CACHE_DIR";

/// Filesystem locations used by the application.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct AppPaths {
    config_dir: PathBuf,
    cache_dir: PathBuf,
}

impl AppPaths {
    /// Creates paths from explicit directories without consulting the process
    /// environment or platform conventions.
    #[must_use]
    pub fn new(config_dir: impl Into<PathBuf>, cache_dir: impl Into<PathBuf>) -> Self {
        Self {
            config_dir: config_dir.into(),
            cache_dir: cache_dir.into(),
        }
    }

    /// Resolves environment overrides first and platform directories second.
    ///
    /// An explicitly empty override is rejected rather than being interpreted
    /// as the current working directory. If both overrides are present, no
    /// platform directory lookup is required.
    pub fn from_env() -> Result<Self, AppPathsError> {
        let config = nonempty_override(env::var_os(CONFIG_DIR_ENV), CONFIG_DIR_ENV)?;
        let cache = nonempty_override(env::var_os(CACHE_DIR_ENV), CACHE_DIR_ENV)?;

        if let (Some(config_dir), Some(cache_dir)) = (config.clone(), cache.clone()) {
            return Ok(Self::new(config_dir, cache_dir));
        }

        let project = ProjectDirs::from("ai", "rust-pie", "rust-pie")
            .ok_or(AppPathsError::NoProjectDirectories)?;
        Ok(Self::new(
            config.map_or_else(|| project.config_dir().to_path_buf(), PathBuf::from),
            cache.map_or_else(|| project.cache_dir().to_path_buf(), PathBuf::from),
        ))
    }

    /// Returns the persistent configuration directory.
    #[must_use]
    pub fn config_dir(&self) -> &Path {
        &self.config_dir
    }

    /// Returns the replaceable cache directory.
    #[must_use]
    pub fn cache_dir(&self) -> &Path {
        &self.cache_dir
    }

    /// Returns the default settings file location.
    #[must_use]
    pub fn settings_file(&self) -> PathBuf {
        self.config_dir.join("settings.json")
    }

    /// Returns the default providers file location.
    #[must_use]
    pub fn providers_file(&self) -> PathBuf {
        self.config_dir.join("providers.json")
    }

    /// Returns the directory containing named profiles.
    #[must_use]
    pub fn profiles_dir(&self) -> PathBuf {
        self.config_dir.join("profiles")
    }

    /// Creates the configuration and cache directories, including missing
    /// parents. Existing directories are left untouched.
    pub fn ensure_dirs(&self) -> Result<(), AppPathsError> {
        for path in [&self.config_dir, &self.cache_dir] {
            fs::create_dir_all(path).map_err(|source| AppPathsError::CreateDirectory {
                path: path.clone(),
                source,
            })?;
        }
        Ok(())
    }
}

fn nonempty_override(
    value: Option<OsString>,
    variable: &'static str,
) -> Result<Option<PathBuf>, AppPathsError> {
    value
        .map(|value| {
            if value.is_empty() {
                Err(AppPathsError::EmptyOverride { variable })
            } else {
                Ok(PathBuf::from(value))
            }
        })
        .transpose()
}

/// Errors encountered while resolving or creating application directories.
#[derive(Debug, Error)]
pub enum AppPathsError {
    /// The platform could not provide configuration and cache directories.
    #[error("the operating system has no configuration directory for this user")]
    NoProjectDirectories,
    /// An environment override was present but empty.
    #[error("{variable} must not be empty")]
    EmptyOverride { variable: &'static str },
    /// A required directory could not be created.
    #[error("could not create directory {path}: {source}")]
    CreateDirectory {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_paths_derive_standard_files() {
        let paths = AppPaths::new("/config/rust-pie", "/cache/rust-pie");

        assert_eq!(
            paths.settings_file(),
            Path::new("/config/rust-pie/settings.json")
        );
        assert_eq!(
            paths.providers_file(),
            Path::new("/config/rust-pie/providers.json")
        );
        assert_eq!(paths.profiles_dir(), Path::new("/config/rust-pie/profiles"));
        assert_eq!(paths.cache_dir(), Path::new("/cache/rust-pie"));
    }

    #[test]
    fn ensure_dirs_creates_both_trees() {
        let temp = tempfile::tempdir().expect("tempdir");
        let paths = AppPaths::new(temp.path().join("nested/config"), temp.path().join("cache"));

        paths.ensure_dirs().expect("create application directories");

        assert!(paths.config_dir().is_dir());
        assert!(paths.cache_dir().is_dir());
    }

    #[test]
    fn empty_override_is_rejected() {
        let error = nonempty_override(Some(OsString::new()), CONFIG_DIR_ENV)
            .expect_err("empty override must not select the current directory");

        assert!(matches!(
            error,
            AppPathsError::EmptyOverride {
                variable: CONFIG_DIR_ENV
            }
        ));
    }
}
