//! Wire protocols of the model gateway.
//!
//! A gateway request is written in one of four wire protocols and its reply,
//! streamed or not, is written in the same one. This crate names those
//! protocols ([`WireProtocol`]) and the static HTTP paths that select them
//! ([`Route`]); it moves no bytes and opens no socket.
//!
//! ```
//! use rp_protocol::{Route, WireProtocol};
//!
//! let protocol: WireProtocol = "anthropic-messages".parse().unwrap();
//! assert_eq!(protocol, WireProtocol::AnthropicMessages);
//! assert_eq!(Route::from_path("/v1/messages").unwrap().protocol(), protocol);
//! ```

mod protocol;
mod route;

pub use protocol::{UnknownProtocol, WireProtocol};
pub use route::{Route, UnknownRoute};
