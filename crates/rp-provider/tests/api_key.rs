//! What a consumer of `rp-provider` can rely on: a key is kept as given,
//! an empty one is refused, and nothing that prints a key prints its value.

use rp_provider::{ApiKey, ApiKeyError};

#[derive(Debug)]
#[allow(dead_code)]
struct Provider {
    id: String,
    key: ApiKey,
}

#[test]
fn the_key_is_kept_exactly_as_given() {
    for raw in [
        "sk-test-not-a-real-key",
        "  sk-with-surrounding-space  ",
        "密钥-with-unicode-🔑",
        "sk-with-\ttab-and-\nnewline",
    ] {
        let key = ApiKey::new(raw).expect("a non-empty key is accepted");
        assert_eq!(key.expose_secret(), raw);
    }

    let owned = String::from("sk-from-a-string");
    assert_eq!(
        ApiKey::new(owned.clone())
            .expect("accepted")
            .expose_secret(),
        owned
    );
}

#[test]
fn an_empty_or_blank_key_is_refused() {
    for raw in ["", " ", "   ", "\t", "\n", " \t\r\n "] {
        assert_eq!(
            ApiKey::new(raw).unwrap_err(),
            ApiKeyError::Empty,
            "{raw:?} must be refused"
        );
    }
    assert_eq!(ApiKeyError::Empty.to_string(), "an API key cannot be empty");
}

#[test]
fn debug_prints_the_same_fixed_redaction_for_every_key() {
    let short = ApiKey::new("a").expect("accepted");
    let long = ApiKey::new("sk-ant-api03-".to_owned() + &"x".repeat(200)).expect("accepted");
    let looks_like_the_redaction = ApiKey::new("***").expect("accepted");

    for key in [&short, &long, &looks_like_the_redaction] {
        assert_eq!(format!("{key:?}"), "ApiKey(\"***\")");
    }

    // The alternate form must not open a second path out either.
    let alternate = format!("{long:#?}");
    assert!(alternate.contains("***"), "{alternate}");
    assert!(!alternate.contains("sk-ant-api03"), "{alternate}");

    // The redaction is fixed: it does not grow with the key, so its length
    // is not in the output either.
    assert_eq!(format!("{short:?}"), format!("{long:?}"));
}

#[test]
fn a_struct_that_holds_a_key_does_not_leak_it() {
    let secret = "sk-live-do-not-log-me";
    let provider = Provider {
        id: "acme".to_owned(),
        key: ApiKey::new(secret).expect("accepted"),
    };

    let printed = format!("{provider:?}");

    assert!(printed.contains("acme"));
    assert!(printed.contains("***"));
    assert!(!printed.contains(secret));
    assert!(!printed.contains("sk-live"));
}

#[test]
fn keys_compare_by_their_value() {
    let key = ApiKey::new("sk-live-1").expect("accepted");

    assert_eq!(key, ApiKey::new("sk-live-1").expect("accepted"));
    assert_eq!(key.clone(), key);
    assert_ne!(key, ApiKey::new("sk-live-2").expect("accepted"));
    assert_ne!(
        key,
        ApiKey::new("sk-live-1-and-more").expect("accepted"),
        "a longer key that starts with this one is a different key"
    );
}
