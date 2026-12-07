//! The domain model of coding agents and how they are wired to rust-pie.
//!
//! An agent's config is a file anyone can write: the agent's own setup, an
//! installer, another switcher. What rust-pie says about an agent therefore
//! has two parts, both of which are values in this crate:
//!
//! - its [`WiringState`]: whether the gateway is in the agent's config;
//! - its [`Drift`], when what rust-pie last set on the agent no longer
//!   holds, with the [`DriftKind`] saying what is off.
//!
//! The strings of both enums are the baseline's, kept stable because the
//! Web UI, the CLI and stored records read them. Nothing here reads or
//! writes an agent's config file: that is the wiring layer, which is built
//! on these values.

mod drift;
mod wiring;

pub use drift::{Drift, DriftKind, UnknownDriftKind};
pub use wiring::{UnknownWiringState, WiringState};
