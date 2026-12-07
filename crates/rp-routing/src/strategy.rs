use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// How the gateway spreads requests over the keys, accounts or group
/// members it can route a request to.
///
/// The name is the one saved in `providers.json`, a routing group and a
/// gateway key, and the one the CLI prints: [`FromStr`], [`Display`] and
/// serde all use [`RoutingStrategy::as_str`]. Anything else — another
/// spelling, another case, a routing a plugin serves — is refused rather
/// than mapped to a nearby strategy.
///
/// A routing a plugin registers (`<plugin>/<name>`) is not one of these and
/// stays a string where it is read; only the gateway's own strategies are
/// an enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum RoutingStrategy {
    /// The default: the gateway's own order, which weighs each member's
    /// health, quota and speed.
    Smart,
    /// The listed order, first to last.
    Order,
    /// Round-robin over the members, each taking the next request.
    Rotate,
    /// The member used least lately first.
    Usage,
    /// The member with the most allowance left per hour until it renews.
    Pace,
    /// Each member's share follows its weight.
    Weight,
    /// What costs nothing first, then what spends allowance.
    Free,
    /// The member that answered the model fastest lately first.
    Fast,
    /// Stays on one member until it is used up, then goes on to the next.
    Drain,
    /// Picks as [`Pace`](Self::Pace) does, then stays on it as
    /// [`Drain`](Self::Drain) does.
    PaceDrain,
    /// The member whose model costs least at the request's time first.
    Cheap,
    /// Free quota before paid, the free quota lost soonest first.
    Expiring,
    /// Free quota as [`Expiring`](Self::Expiring) spends it, then the paid
    /// by price as [`Cheapest`](Self::Cheap) prices them.
    FreeCheap,
    /// The member with the smallest context window that holds the request,
    /// so the large windows are kept for long requests.
    Fit,
}

impl RoutingStrategy {
    /// Every strategy, in the order the gateway lists them.
    pub const ALL: [Self; 14] = [
        Self::Smart,
        Self::Order,
        Self::Rotate,
        Self::Usage,
        Self::Pace,
        Self::Weight,
        Self::Free,
        Self::Fast,
        Self::Drain,
        Self::PaceDrain,
        Self::Cheap,
        Self::Expiring,
        Self::FreeCheap,
        Self::Fit,
    ];

    /// The name this strategy is saved and printed as.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Smart => "smart",
            Self::Order => "order",
            Self::Rotate => "rotate",
            Self::Usage => "usage",
            Self::Pace => "pace",
            Self::Weight => "weight",
            Self::Free => "free",
            Self::Fast => "fast",
            Self::Drain => "drain",
            Self::PaceDrain => "pace-drain",
            Self::Cheap => "cheap",
            Self::Expiring => "expiring",
            Self::FreeCheap => "free-cheap",
            Self::Fit => "fit",
        }
    }
}

impl Default for RoutingStrategy {
    /// [`Smart`](Self::Smart), the routing a member with none saved uses.
    fn default() -> Self {
        Self::Smart
    }
}

impl fmt::Display for RoutingStrategy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for RoutingStrategy {
    type Err = UnknownRoutingStrategy;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .iter()
            .copied()
            .find(|strategy| strategy.as_str() == value)
            .ok_or_else(|| UnknownRoutingStrategy {
                value: value.to_owned(),
            })
    }
}

impl Serialize for RoutingStrategy {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for RoutingStrategy {
    /// Reads the name a [`Display`] writes. A JSON value that is not a
    /// string, and a string that names no strategy, are both errors: a
    /// configuration this build cannot honour is refused, not rounded to
    /// the nearest strategy.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        value.parse().map_err(serde::de::Error::custom)
    }
}

/// A routing name that is not one of the gateway's own strategies.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "unknown routing strategy {value:?}; expected one of {}",
    known_names()
)]
pub struct UnknownRoutingStrategy {
    /// The name that was refused, exactly as it was given.
    pub value: String,
}

fn known_names() -> String {
    RoutingStrategy::ALL
        .iter()
        .map(|strategy| strategy.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}
