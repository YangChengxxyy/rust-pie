//! Where one plugin is in its life, and the moves that take it there.

use std::fmt;

use thiserror::Error;

/// Where a plugin is in its life.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum State {
    /// Turned off; nothing of it is registered.
    Off,
    /// Wanted, waiting for a service nothing provides yet.
    Pending,
    /// Applied; what it registered is in place.
    Active,
    /// Its `apply` returned an error or panicked; what it registered was undone.
    Failed,
    /// Turned off at run time; what it registered is gone.
    Disposed,
}

impl State {
    /// The name the plugins API and the window use.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Pending => "pending",
            Self::Active => "active",
            Self::Failed => "failed",
            Self::Disposed => "disposed",
        }
    }
}

impl fmt::Display for State {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A move the lifecycle does not allow.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum TransitionError {
    /// The plugin is not in a state from which this move is allowed.
    #[error("a plugin that is {state} cannot be {action}")]
    NotAllowed {
        /// Where the plugin is now.
        state: State,
        /// What was asked of it.
        action: &'static str,
    },
    /// A failure was recorded with no reason, which would leave nothing to show.
    #[error("a plugin that failed needs a reason")]
    MissingReason,
}

/// The life of one plugin: its state, what kept it from active, and the
/// moves between states.
///
/// Every move is checked before anything changes, so a refused move returns
/// a [`TransitionError`] and leaves both the state and the reason as they
/// were.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lifecycle {
    state: State,
    why: Option<String>,
}

impl Lifecycle {
    /// A plugin that is off.
    pub fn new() -> Self {
        Self {
            state: State::Off,
            why: None,
        }
    }

    /// Where the plugin is now.
    pub fn state(&self) -> State {
        self.state
    }

    /// What kept it from active: the service it waits for, or the error it
    /// failed with. Nothing while it is active, off or disposed.
    pub fn why(&self) -> Option<&str> {
        self.why.as_deref()
    }

    /// Turns the plugin on: [`State::Off`] or [`State::Disposed`] to
    /// [`State::Pending`].
    pub fn enable(&mut self) -> Result<(), TransitionError> {
        match self.state {
            State::Off | State::Disposed => {
                self.state = State::Pending;
                self.why = None;
                Ok(())
            }
            state => Err(TransitionError::NotAllowed {
                state,
                action: "enabled",
            }),
        }
    }

    /// Records what a pending plugin waits for. It stays [`State::Pending`].
    pub fn wait_for(&mut self, why: impl Into<String>) -> Result<(), TransitionError> {
        if self.state != State::Pending {
            return Err(TransitionError::NotAllowed {
                state: self.state,
                action: "held waiting",
            });
        }
        self.why = Some(why.into());
        Ok(())
    }

    /// Applies the plugin: [`State::Pending`] to [`State::Active`]. What it
    /// waited for is gone.
    pub fn activate(&mut self) -> Result<(), TransitionError> {
        if self.state != State::Pending {
            return Err(TransitionError::NotAllowed {
                state: self.state,
                action: "activated",
            });
        }
        self.state = State::Active;
        self.why = None;
        Ok(())
    }

    /// Records that applying it failed: [`State::Pending`] to
    /// [`State::Failed`], keeping the reason shown for it.
    pub fn fail(&mut self, why: impl Into<String>) -> Result<(), TransitionError> {
        if self.state != State::Pending {
            return Err(TransitionError::NotAllowed {
                state: self.state,
                action: "failed",
            });
        }
        let why = why.into();
        if why.trim().is_empty() {
            return Err(TransitionError::MissingReason);
        }
        self.state = State::Failed;
        self.why = Some(why);
        Ok(())
    }

    /// Turns off a plugin that was never applied: [`State::Pending`] or
    /// [`State::Failed`] to [`State::Off`].
    pub fn turn_off(&mut self) -> Result<(), TransitionError> {
        match self.state {
            State::Pending | State::Failed => {
                self.state = State::Off;
                self.why = None;
                Ok(())
            }
            state => Err(TransitionError::NotAllowed {
                state,
                action: "turned off",
            }),
        }
    }

    /// Releases what an applied plugin registered: [`State::Active`] to
    /// [`State::Disposed`].
    pub fn dispose(&mut self) -> Result<(), TransitionError> {
        if self.state != State::Active {
            return Err(TransitionError::NotAllowed {
                state: self.state,
                action: "disposed",
            });
        }
        self.state = State::Disposed;
        self.why = None;
        Ok(())
    }
}

impl Default for Lifecycle {
    fn default() -> Self {
        Self::new()
    }
}
