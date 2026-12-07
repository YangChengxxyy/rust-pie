//! How an agent differs from what rust-pie last set on it.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// What keeps an agent off what rust-pie last set on it.
///
/// The text of each kind is the baseline's and is what the Web UI, the CLI
/// and stored records use; it is written and read in lower case and
/// nothing else is accepted.
///
/// ```
/// use rp_agent::DriftKind;
///
/// assert_eq!(DriftKind::Unwired.to_string(), "unwired");
/// assert_eq!("proxied".parse::<DriftKind>().unwrap(), DriftKind::Proxied);
/// assert!("drifted".parse::<DriftKind>().is_err());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DriftKind {
    /// The model is rust-pie's, but the config no longer sends it through
    /// the gateway.
    Unwired,
    /// The config is right, but something beyond it that setting it again
    /// cannot change takes the agent's requests elsewhere.
    Outside,
    /// A model rust-pie set was replaced by one of the agent's own.
    Replaced,
    /// The config is right, yet the agent was used since and nothing of it
    /// reached the gateway: it runs on an old config, or something outside
    /// the file overrides it.
    Bypassed,
    /// The config is right, but the address off loopback it names the
    /// gateway at does not answer.
    Unreachable,
    /// The config is right, but the agent sends its requests for the
    /// gateway through a proxy that does not pass them on to it.
    Proxied,
}

impl DriftKind {
    /// Every drift kind.
    pub const ALL: [DriftKind; 6] = [
        DriftKind::Unwired,
        DriftKind::Outside,
        DriftKind::Replaced,
        DriftKind::Bypassed,
        DriftKind::Unreachable,
        DriftKind::Proxied,
    ];

    /// The kind's stable text.
    pub fn as_str(self) -> &'static str {
        match self {
            DriftKind::Unwired => "unwired",
            DriftKind::Outside => "outside",
            DriftKind::Replaced => "replaced",
            DriftKind::Bypassed => "bypassed",
            DriftKind::Unreachable => "unreachable",
            DriftKind::Proxied => "proxied",
        }
    }
}

/// The text read as a drift kind is not one.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error(
    "a drift kind is one of unwired, outside, replaced, bypassed, unreachable, proxied, not {0:?}"
)]
pub struct UnknownDriftKind(pub String);

impl FromStr for DriftKind {
    type Err = UnknownDriftKind;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        DriftKind::ALL
            .into_iter()
            .find(|kind| kind.as_str() == text)
            .ok_or_else(|| UnknownDriftKind(text.to_owned()))
    }
}

impl fmt::Display for DriftKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// What is off about one agent, and what setting it again would set.
///
/// The JSON keys are the baseline's: `kind`, `field`, `now`, `want`,
/// `detail`, `addr` and `move`. `now`, `addr` and `move` are left out of
/// the JSON when they are empty, as the baseline leaves them out; `field`,
/// `want` and `detail` are always written, and read as empty when a record
/// from elsewhere has none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Drift {
    /// What is off.
    pub kind: DriftKind,
    /// The agent's field the drift shows on, as in `model`.
    #[serde(default)]
    pub field: String,
    /// What that field says now, when it says anything.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub now: String,
    /// What setting it again sets.
    #[serde(default)]
    pub want: String,
    /// What exactly is off, for a tooltip.
    #[serde(default)]
    pub detail: String,
    /// Where an unreachable agent is pointed.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub addr: String,
    /// The address the unreachable agent's host reaches this one at now,
    /// when there is one, which reapplying points it at.
    #[serde(default, rename = "move", skip_serializing_if = "String::is_empty")]
    pub move_to: String,
}

impl Drift {
    /// A drift of `kind` on `field`, which setting again sets to `want`.
    /// [`Self::now`], [`Self::addr`] and [`Self::move_to`] start empty.
    pub fn new(
        kind: DriftKind,
        field: impl Into<String>,
        want: impl Into<String>,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            kind,
            field: field.into(),
            now: String::new(),
            want: want.into(),
            detail: detail.into(),
            addr: String::new(),
            move_to: String::new(),
        }
    }

    /// The same drift, with what the field says now.
    pub fn with_now(mut self, now: impl Into<String>) -> Self {
        self.now = now.into();
        self
    }

    /// The same drift, pointed at `addr`.
    pub fn with_addr(mut self, addr: impl Into<String>) -> Self {
        self.addr = addr.into();
        self
    }

    /// The same drift, with the address to move to.
    pub fn with_move(mut self, move_to: impl Into<String>) -> Self {
        self.move_to = move_to.into();
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_has_its_stable_text() {
        let texts: Vec<&str> = DriftKind::ALL.iter().map(|k| k.as_str()).collect();
        assert_eq!(
            texts,
            [
                "unwired",
                "outside",
                "replaced",
                "bypassed",
                "unreachable",
                "proxied"
            ]
        );
    }

    #[test]
    fn text_reads_back_as_the_kind() {
        for kind in DriftKind::ALL {
            assert_eq!(kind.as_str().parse::<DriftKind>().unwrap(), kind);
            assert_eq!(kind.to_string(), kind.as_str());
        }
    }

    #[test]
    fn another_text_is_an_error_naming_it() {
        for text in ["", "Unwired", "UNWIRED", "drifted", "unwired ", "connected"] {
            assert_eq!(
                text.parse::<DriftKind>(),
                Err(UnknownDriftKind(text.to_owned())),
                "{text:?} was taken as a drift kind"
            );
        }
        assert_eq!(
            "drifted".parse::<DriftKind>().unwrap_err().to_string(),
            "a drift kind is one of unwired, outside, replaced, bypassed, unreachable, proxied, not \"drifted\""
        );
    }

    #[test]
    fn json_uses_the_stable_text() {
        for kind in DriftKind::ALL {
            let json = serde_json::to_string(&kind).unwrap();
            assert_eq!(json, format!("\"{}\"", kind.as_str()));
            assert_eq!(serde_json::from_str::<DriftKind>(&json).unwrap(), kind);
        }
        assert!(serde_json::from_str::<DriftKind>("\"drifted\"").is_err());
        assert!(serde_json::from_str::<DriftKind>("null").is_err());
    }

    #[test]
    fn a_drift_writes_the_baseline_keys_and_leaves_empty_ones_out() {
        let drift = Drift::new(
            DriftKind::Replaced,
            "model",
            "fake/m1",
            "the model is the agent's own",
        )
        .with_now("gpt-5.5");
        assert_eq!(
            serde_json::to_string(&drift).unwrap(),
            r#"{"kind":"replaced","field":"model","now":"gpt-5.5","want":"fake/m1","detail":"the model is the agent's own"}"#
        );
        assert_eq!(
            serde_json::from_str::<Drift>(&serde_json::to_string(&drift).unwrap()).unwrap(),
            drift
        );
    }

    #[test]
    fn an_unreachable_drift_carries_its_addresses() {
        let drift = Drift::new(
            DriftKind::Unreachable,
            "model",
            "fake/m1",
            "the address does not answer",
        )
        .with_addr("192.168.1.10:3426")
        .with_move("172.24.0.1:3426");
        let value: serde_json::Value = serde_json::to_value(&drift).unwrap();
        assert_eq!(value["kind"], "unreachable");
        assert_eq!(value["addr"], "192.168.1.10:3426");
        assert_eq!(value["move"], "172.24.0.1:3426");
        assert!(value.get("now").is_none());
        assert_eq!(serde_json::from_value::<Drift>(value).unwrap(), drift);
    }

    #[test]
    fn a_record_without_the_optional_keys_reads_as_empty_ones() {
        let drift: Drift = serde_json::from_str(
            r#"{"kind":"unwired","field":"model","want":"fake/m1","detail":""}"#,
        )
        .unwrap();
        assert_eq!(drift.kind, DriftKind::Unwired);
        assert_eq!(drift.field, "model");
        assert_eq!(drift.want, "fake/m1");
        assert!(drift.detail.is_empty());
        assert!(drift.now.is_empty());
        assert!(drift.addr.is_empty());
        assert!(drift.move_to.is_empty());
    }

    #[test]
    fn a_record_of_an_unknown_kind_is_refused() {
        assert!(serde_json::from_str::<Drift>(r#"{"kind":"drifted","field":"model"}"#).is_err());
        assert!(serde_json::from_str::<Drift>(r#"{"field":"model"}"#).is_err());
    }
}
