//! What a health answer carries, and what it must not claim.

use rp_api::{HealthResponse, SERVICE_NAME};
use serde_json::json;

#[test]
fn an_answer_carries_the_service_the_caller_s_version_and_the_workspace_state() {
    let health = HealthResponse::new("0.1.0-dev+abc123", true);

    assert_eq!(health.service(), "rust-pie");
    assert_eq!(health.service(), SERVICE_NAME);
    assert_eq!(health.version(), "0.1.0-dev+abc123");
    assert!(health.workspace_ready());
}

#[test]
fn the_two_workspace_states_differ_only_in_that_state() {
    let ready = HealthResponse::ready("0.1.0");
    let initializing = HealthResponse::initializing("0.1.0");

    assert!(ready.workspace_ready());
    assert!(!initializing.workspace_ready());
    assert_eq!(ready.service(), initializing.service());
    assert_eq!(ready.version(), initializing.version());
}

#[test]
fn an_answer_is_the_three_fields_and_nothing_else() {
    let body = serde_json::to_string(&HealthResponse::ready("1.2.3")).unwrap();

    assert_eq!(
        body,
        r#"{"service":"rust-pie","version":"1.2.3","workspace_ready":true}"#
    );
    assert_eq!(
        serde_json::to_value(HealthResponse::initializing("1.2.3")).unwrap(),
        json!({
            "service": "rust-pie",
            "version": "1.2.3",
            "workspace_ready": false,
        })
    );
}

#[test]
fn an_answer_claims_nothing_about_a_gateway() {
    let body = serde_json::to_string(&HealthResponse::ready("0.1.0")).unwrap();

    for word in ["gateway", "listen", "port", "provider", "model"] {
        assert!(
            !body.to_lowercase().contains(word),
            "a health answer must not claim {word}: {body}"
        );
    }
}

#[test]
fn an_answer_reads_back_as_it_was_written() {
    for health in [
        HealthResponse::ready("0.1.0"),
        HealthResponse::initializing("0.1.0-dev"),
    ] {
        let body = serde_json::to_string(&health).unwrap();
        let back: HealthResponse = serde_json::from_str(&body).unwrap();
        assert_eq!(back, health);
    }
}

#[test]
fn another_services_answer_is_refused() {
    let error = serde_json::from_str::<HealthResponse>(
        r#"{"service":"magpie","version":"0.1.5560","workspace_ready":true}"#,
    )
    .unwrap_err();

    assert!(
        error.to_string().contains("rust-pie"),
        "the refusal must name the service expected: {error}"
    );
}

#[test]
fn an_answer_missing_a_field_is_refused() {
    for body in [
        r#"{"service":"rust-pie","version":"0.1.0"}"#,
        r#"{"version":"0.1.0","workspace_ready":true}"#,
        r#"{"service":"rust-pie","workspace_ready":true}"#,
    ] {
        assert!(
            serde_json::from_str::<HealthResponse>(body).is_err(),
            "{body} must not read as a health answer"
        );
    }
}
