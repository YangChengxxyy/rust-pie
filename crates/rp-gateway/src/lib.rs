//! The HTTP entry point of the rust-pie model gateway.
//!
//! This crate owns how the gateway is addressed: the listen address and its
//! default. No server is started here; binding a socket and serving requests
//! belong to the request-lifecycle layer that will sit on top of this
//! configuration.

mod config;

pub use config::{ConfigError, DEFAULT_ADDR, DEFAULT_PORT, GatewayConfig};
