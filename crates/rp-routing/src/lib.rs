//! Routing strategies for rust-pie.
//!
//! A strategy says how the gateway spreads requests over the keys, accounts
//! or group members it can route a request to. [`RoutingStrategy`] is the
//! set the gateway itself serves; it parses from, prints to and serialises
//! as the same name the configuration files and the CLI use.
//!
//! ```
//! use rp_routing::RoutingStrategy;
//!
//! let strategy: RoutingStrategy = "pace-drain".parse()?;
//!
//! assert_eq!(strategy, RoutingStrategy::PaceDrain);
//! assert_eq!(strategy.to_string(), "pace-drain");
//! # Ok::<(), rp_routing::UnknownRoutingStrategy>(())
//! ```

mod strategy;

pub use strategy::{RoutingStrategy, UnknownRoutingStrategy};
