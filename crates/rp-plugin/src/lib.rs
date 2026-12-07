//! Built-in plugin lifecycle for rust-pie.
//!
//! A built-in plugin is a part of rust-pie not everyone needs. This crate
//! holds where one is in its life — off, pending, active, failed, disposed —
//! and the moves between those states. The registry that knows which plugins
//! exist, the services they reach each other through and the Bun host for
//! community plugins belong to the layers that own them, not here.
//!
//! The rules, as magpie's built-in runtime states them:
//!
//! - A plugin is turned on before it is applied: it goes [`State::Pending`]
//!   first, where it can say what it waits for, and only then to
//!   [`State::Active`].
//! - A plugin whose apply fails is [`State::Failed`] and keeps the reason
//!   shown for it. It is not applied again; turning it off takes it back to
//!   [`State::Off`].
//! - What an applied plugin registered is released by [`Lifecycle::dispose`],
//!   the only move out of [`State::Active`]. A plugin that was never applied
//!   has nothing to release and is turned off instead.
//! - A released plugin can be turned on again.
//! - A move that is not allowed is refused with a [`TransitionError`], and
//!   the plugin's state and reason are left as they were.
//!
//! ```
//! use rp_plugin::{Lifecycle, State, TransitionError};
//!
//! let mut life = Lifecycle::new();
//! life.enable()?;
//! life.wait_for("waiting for settings")?;
//! life.activate()?;
//! life.dispose()?;
//! assert_eq!(life.state(), State::Disposed);
//!
//! // A refused move changes nothing.
//! let mut off = Lifecycle::new();
//! assert!(off.activate().is_err());
//! assert_eq!(off.state(), State::Off);
//! # Ok::<(), TransitionError>(())
//! ```

mod state;

pub use state::{Lifecycle, State, TransitionError};
