//! The lifecycle's legal chains and the moves it refuses.

use rp_plugin::{Lifecycle, State, TransitionError};

fn pending() -> Lifecycle {
    let mut life = Lifecycle::new();
    life.enable().unwrap();
    life
}

fn active() -> Lifecycle {
    let mut life = pending();
    life.activate().unwrap();
    life
}

fn failed() -> Lifecycle {
    let mut life = pending();
    life.fail("apply failed").unwrap();
    life
}

fn disposed() -> Lifecycle {
    let mut life = active();
    life.dispose().unwrap();
    life
}

/// A move that must be refused, and must leave the plugin where it was.
fn refused(
    life: &mut Lifecycle,
    from: State,
    action: &'static str,
    attempt: impl FnOnce(&mut Lifecycle) -> Result<(), TransitionError>,
) {
    assert_eq!(life.state(), from);
    let error = attempt(life).expect_err("the move must be refused");
    assert_eq!(
        error,
        TransitionError::NotAllowed {
            state: from,
            action
        }
    );
    assert_eq!(
        life.state(),
        from,
        "a refused move must leave the plugin in {from}"
    );
}

#[test]
fn a_plugin_is_applied_and_released_and_applied_again() {
    let mut life = Lifecycle::new();
    assert_eq!(life.state(), State::Off);
    assert_eq!(life.why(), None);

    life.enable().unwrap();
    assert_eq!(life.state(), State::Pending);

    life.activate().unwrap();
    assert_eq!(life.state(), State::Active);
    assert_eq!(life.why(), None);

    life.dispose().unwrap();
    assert_eq!(life.state(), State::Disposed);

    life.enable().unwrap();
    assert_eq!(life.state(), State::Pending);
    life.activate().unwrap();
    assert_eq!(life.state(), State::Active);
}

#[test]
fn a_waiting_plugin_says_what_it_waits_for_until_it_is_applied() {
    let mut life = pending();
    life.wait_for("waiting for settings").unwrap();
    assert_eq!(life.state(), State::Pending);
    assert_eq!(life.why(), Some("waiting for settings"));

    life.wait_for("waiting for gateway").unwrap();
    assert_eq!(life.why(), Some("waiting for gateway"));

    life.activate().unwrap();
    assert_eq!(life.why(), None);
}

#[test]
fn a_failed_plugin_keeps_its_reason() {
    let mut life = pending();
    life.fail("no masker").unwrap();
    assert_eq!(life.state(), State::Failed);
    assert_eq!(life.why(), Some("no masker"));
}

#[test]
fn a_plugin_that_was_never_applied_goes_back_off() {
    let mut waiting = pending();
    waiting.wait_for("waiting for settings").unwrap();
    waiting.turn_off().unwrap();
    assert_eq!(waiting.state(), State::Off);
    assert_eq!(waiting.why(), None);

    let mut broken = failed();
    broken.turn_off().unwrap();
    assert_eq!(broken.state(), State::Off);
    assert_eq!(broken.why(), None);
}

#[test]
fn an_off_plugin_can_only_be_enabled() {
    let mut life = Lifecycle::new();
    refused(&mut life, State::Off, "activated", |life| life.activate());
    refused(&mut life, State::Off, "failed", |life| life.fail("x"));
    refused(&mut life, State::Off, "held waiting", |life| {
        life.wait_for("x")
    });
    refused(&mut life, State::Off, "turned off", |life| life.turn_off());
    refused(&mut life, State::Off, "disposed", |life| life.dispose());
}

#[test]
fn a_pending_plugin_cannot_be_enabled_again_or_released() {
    let mut life = pending();
    refused(&mut life, State::Pending, "enabled", |life| life.enable());
    refused(&mut life, State::Pending, "disposed", |life| life.dispose());
    assert_eq!(life.why(), None);
}

#[test]
fn an_active_plugin_is_only_released() {
    let mut life = active();
    refused(&mut life, State::Active, "enabled", |life| life.enable());
    refused(&mut life, State::Active, "held waiting", |life| {
        life.wait_for("x")
    });
    refused(&mut life, State::Active, "failed", |life| life.fail("x"));
    refused(&mut life, State::Active, "turned off", |life| {
        life.turn_off()
    });
}

#[test]
fn a_failed_plugin_is_not_applied_again() {
    let mut life = failed();
    refused(&mut life, State::Failed, "enabled", |life| life.enable());
    refused(&mut life, State::Failed, "activated", |life| {
        life.activate()
    });
    refused(&mut life, State::Failed, "held waiting", |life| {
        life.wait_for("x")
    });
    refused(&mut life, State::Failed, "disposed", |life| life.dispose());
    assert_eq!(life.why(), Some("apply failed"));
}

#[test]
fn a_disposed_plugin_can_only_be_enabled_again() {
    let mut life = disposed();
    refused(&mut life, State::Disposed, "activated", |life| {
        life.activate()
    });
    refused(&mut life, State::Disposed, "failed", |life| life.fail("x"));
    refused(&mut life, State::Disposed, "held waiting", |life| {
        life.wait_for("x")
    });
    refused(&mut life, State::Disposed, "turned off", |life| {
        life.turn_off()
    });
    refused(&mut life, State::Disposed, "disposed", |life| {
        life.dispose()
    });
}

#[test]
fn a_failure_with_no_reason_is_refused_and_leaves_the_plugin_pending() {
    let mut life = pending();
    life.wait_for("waiting for settings").unwrap();

    for empty in ["", "   "] {
        assert_eq!(life.fail(empty), Err(TransitionError::MissingReason));
        assert_eq!(life.state(), State::Pending);
        assert_eq!(life.why(), Some("waiting for settings"));
    }
}

#[test]
fn the_states_are_named_as_the_plugins_api_names_them() {
    let names: Vec<&str> = [
        State::Off,
        State::Pending,
        State::Active,
        State::Failed,
        State::Disposed,
    ]
    .iter()
    .map(|state| state.as_str())
    .collect();
    assert_eq!(names, ["off", "pending", "active", "failed", "disposed"]);
    assert_eq!(State::Failed.to_string(), "failed");
}

#[test]
fn a_refused_move_says_what_was_asked_of_what() {
    let error = Lifecycle::new().activate().unwrap_err();
    assert_eq!(
        error.to_string(),
        "a plugin that is off cannot be activated"
    );
    assert_eq!(
        TransitionError::MissingReason.to_string(),
        "a plugin that failed needs a reason"
    );
}
