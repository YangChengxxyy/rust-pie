//! Whether the gateway is in an agent's config.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Whether rust-pie is in an agent's config.
///
/// The text of each state is the baseline's and is what the Web UI, the
/// CLI and stored records use; it is written and read in lower case and
/// nothing else is accepted.
///
/// ```
/// use rp_agent::WiringState;
///
/// assert_eq!(WiringState::Connected.to_string(), "connected");
/// assert_eq!("disconnected".parse::<WiringState>().unwrap(), WiringState::Disconnected);
/// assert!("Connected".parse::<WiringState>().is_err());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WiringState {
    /// The agent's config sends no request through the gateway.
    Disconnected,
    /// The agent's config sends its requests through the gateway.
    Connected,
}

impl WiringState {
    /// Every wiring state.
    pub const ALL: [WiringState; 2] = [WiringState::Disconnected, WiringState::Connected];

    /// The state's stable text.
    pub fn as_str(self) -> &'static str {
        match self {
            WiringState::Disconnected => "disconnected",
            WiringState::Connected => "connected",
        }
    }

    /// Whether the agent is connected.
    pub fn is_connected(self) -> bool {
        self == WiringState::Connected
    }
}

/// The text read as a wiring state is not one.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("an agent's wiring state is \"connected\" or \"disconnected\", not {0:?}")]
pub struct UnknownWiringState(pub String);

impl FromStr for WiringState {
    type Err = UnknownWiringState;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match text {
            "disconnected" => Ok(WiringState::Disconnected),
            "connected" => Ok(WiringState::Connected),
            other => Err(UnknownWiringState(other.to_owned())),
        }
    }
}

impl fmt::Display for WiringState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_state_has_its_stable_text() {
        let texts: Vec<&str> = WiringState::ALL.iter().map(|s| s.as_str()).collect();
        assert_eq!(texts, ["disconnected", "connected"]);
    }

    #[test]
    fn text_reads_back_as_the_state() {
        for state in WiringState::ALL {
            assert_eq!(state.as_str().parse::<WiringState>().unwrap(), state);
            assert_eq!(state.to_string(), state.as_str());
        }
    }

    #[test]
    fn only_connected_is_connected() {
        assert!(WiringState::Connected.is_connected());
        assert!(!WiringState::Disconnected.is_connected());
    }

    #[test]
    fn another_text_is_an_error_naming_it() {
        for text in [
            "",
            "Connected",
            "CONNECTED",
            "wired",
            "connected ",
            "unwired",
        ] {
            assert_eq!(
                text.parse::<WiringState>(),
                Err(UnknownWiringState(text.to_owned())),
                "{text:?} was taken as a wiring state"
            );
        }
        assert_eq!(
            "wired".parse::<WiringState>().unwrap_err().to_string(),
            "an agent's wiring state is \"connected\" or \"disconnected\", not \"wired\""
        );
    }

    #[test]
    fn json_uses_the_stable_text() {
        for state in WiringState::ALL {
            let json = serde_json::to_string(&state).unwrap();
            assert_eq!(json, format!("\"{}\"", state.as_str()));
            assert_eq!(serde_json::from_str::<WiringState>(&json).unwrap(), state);
        }
    }

    #[test]
    fn json_of_another_text_is_an_error() {
        assert!(serde_json::from_str::<WiringState>("\"wired\"").is_err());
        assert!(serde_json::from_str::<WiringState>("\"Connected\"").is_err());
        assert!(serde_json::from_str::<WiringState>("1").is_err());
    }
}
