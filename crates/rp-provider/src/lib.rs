//! Provider credentials for rust-pie.
//!
//! A key is held in an [`ApiKey`], which keeps the value exactly as it was
//! given and hands it back only through [`ApiKey::expose_secret`]. Anything
//! that prints a value it happens to hold — a `{:?}` of a struct, a log
//! line, an error message — prints a fixed redaction instead, so a key
//! cannot reach a log by being inside something else that is logged.

mod api_key;

pub use api_key::{ApiKey, ApiKeyError};
