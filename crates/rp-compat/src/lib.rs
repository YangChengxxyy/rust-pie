//! Compatibility helpers for differential testing.
//!
//! The Go gateway and the Rust one must produce the same event sequence for
//! the same bytes, so the pieces that interpret those bytes live here, where
//! a test can drive them chunk by chunk and compare. Nothing in this crate
//! opens a socket.
//!
//! [`SseDecoder`] is an incremental Server-Sent Events decoder: feed it
//! whatever the network handed you, in whatever sizes, and it dispatches the
//! same events a one-shot reader would.
//!
//! ```
//! use rp_compat::SseDecoder;
//!
//! let mut decoder = SseDecoder::new();
//! assert!(decoder.push(b"event: ping\r\ndata: he").is_empty());
//! let events = decoder.push(b"llo\r\n\r\n");
//! assert_eq!(events.len(), 1);
//! assert_eq!(events[0].event, "ping");
//! assert_eq!(events[0].data, "hello");
//! ```

mod sse;

pub use sse::{DiscardedTail, SseDecoder, SseEvent};
