//! Shared foundations for rust-pie.
//!
//! This crate deliberately contains no gateway or provider policy. It owns
//! application paths and durable file primitives shared by higher layers.

mod atomic;
mod paths;

pub use atomic::{AtomicWriteError, atomic_write};
pub use paths::{AppPaths, AppPathsError, CACHE_DIR_ENV, CONFIG_DIR_ENV};
