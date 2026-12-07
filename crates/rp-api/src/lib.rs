//! Application services shared by rust-pie's Web UI, CLI and desktop shell.
//!
//! This crate holds the answers those entry points give. It registers no
//! HTTP route: a caller serves what it builds here.

use serde::de::{self, Deserializer};
use serde::{Deserialize, Serialize};

/// The service name every answer of this crate carries.
pub const SERVICE_NAME: &str = "rust-pie";

/// What a health check is answered with: which service answered, which
/// version of it, and whether the workspace this process serves has
/// finished initializing.
///
/// It says nothing about the Gateway. A health answer is not a claim that a
/// listener is up, that a provider is signed in or that a model can be
/// served; those belong to the checks that ask for them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HealthResponse {
    service: String,
    version: String,
    workspace_ready: bool,
}

impl HealthResponse {
    /// A health answer of `version`, with the state of the workspace.
    pub fn new(version: impl Into<String>, workspace_ready: bool) -> Self {
        Self {
            service: SERVICE_NAME.to_string(),
            version: version.into(),
            workspace_ready,
        }
    }

    /// A health answer of `version` whose workspace has finished
    /// initializing.
    pub fn ready(version: impl Into<String>) -> Self {
        Self::new(version, true)
    }

    /// A health answer of `version` whose workspace is still initializing.
    pub fn initializing(version: impl Into<String>) -> Self {
        Self::new(version, false)
    }

    /// The service that answered, always [`SERVICE_NAME`].
    pub fn service(&self) -> &str {
        &self.service
    }

    /// The version the caller gave.
    pub fn version(&self) -> &str {
        &self.version
    }

    /// Whether the workspace has finished initializing.
    pub fn workspace_ready(&self) -> bool {
        self.workspace_ready
    }
}

impl<'de> Deserialize<'de> for HealthResponse {
    /// Reads an answer of this service back. One that names another service
    /// is refused, so a caller cannot read another program's health answer
    /// as this one's.
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct Wire {
            service: String,
            version: String,
            workspace_ready: bool,
        }

        let wire = Wire::deserialize(deserializer)?;
        if wire.service != SERVICE_NAME {
            return Err(de::Error::custom(format!(
                "health response service must be {SERVICE_NAME:?}, got {:?}",
                wire.service
            )));
        }
        Ok(Self {
            service: wire.service,
            version: wire.version,
            workspace_ready: wire.workspace_ready,
        })
    }
}
