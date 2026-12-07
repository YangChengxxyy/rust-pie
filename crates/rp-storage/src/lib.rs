//! What rust-pie stores: usage counts, and later the sessions and indexes
//! built from them.
//!
//! The gateway serves one request at a time and adds its token counts to
//! running totals; a total that wrapped around would report less usage
//! than was spent. The counters in [`usage`] therefore add with a check,
//! and an addition that does not fit is refused instead of wrapped.

pub mod usage;

pub use usage::{Usage, UsageField, UsageOverflow};
