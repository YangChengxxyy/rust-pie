//! What a consumer of `rp-routing` can rely on: the names a strategy is
//! saved and printed as, and that nothing else is accepted as one.

use serde_json::{Value, json};

use rp_routing::{RoutingStrategy, UnknownRoutingStrategy};

const NAMES: [&str; 14] = [
    "smart",
    "order",
    "rotate",
    "usage",
    "pace",
    "weight",
    "free",
    "fast",
    "drain",
    "pace-drain",
    "cheap",
    "expiring",
    "free-cheap",
    "fit",
];

#[test]
fn every_strategy_has_the_name_the_configuration_files_use() {
    let listed: Vec<&str> = RoutingStrategy::ALL
        .iter()
        .map(|strategy| strategy.as_str())
        .collect();

    assert_eq!(listed, NAMES, "the set and the order the gateway lists");
    for name in NAMES {
        let strategy: RoutingStrategy = name.parse().expect("a known name parses");
        assert_eq!(strategy.to_string(), name, "Display is the same name");
        assert_eq!(
            strategy,
            name.parse::<RoutingStrategy>().expect("parses again")
        );
    }
}

#[test]
fn an_unknown_name_is_refused_and_echoed_back() {
    for raw in [
        "",
        " ",
        "Smart",
        "SMART",
        "pace_drain",
        "pace drain",
        "pacedrain",
        "smart ",
        " manual",
        "sideways",
        "acme/sticky",
    ] {
        let error = raw
            .parse::<RoutingStrategy>()
            .expect_err("must not be taken for a strategy");

        assert_eq!(error.value, raw);
        let message = error.to_string();
        assert!(message.contains(&format!("{raw:?}")), "{message}");
        assert!(message.contains("pace-drain"), "{message}");
        assert!(message.contains("free-cheap"), "{message}");
    }
}

#[test]
fn the_error_compares_by_the_name_it_refused() {
    let refused = "sideways".parse::<RoutingStrategy>().unwrap_err();

    assert_eq!(
        refused,
        UnknownRoutingStrategy {
            value: "sideways".to_owned()
        }
    );
    assert_ne!(
        refused,
        UnknownRoutingStrategy {
            value: "other".to_owned()
        }
    );
}

#[test]
fn serde_writes_the_name_and_reads_it_back() {
    for strategy in RoutingStrategy::ALL {
        let text = serde_json::to_string(&strategy).expect("serialise");
        assert_eq!(text, format!("\"{}\"", strategy.as_str()));
        assert_eq!(
            serde_json::from_str::<RoutingStrategy>(&text).expect("deserialise"),
            strategy
        );
        assert_eq!(
            serde_json::to_value(strategy).expect("to value"),
            json!(strategy.as_str())
        );
    }
}

#[test]
fn serde_refuses_a_value_that_is_not_a_strategy_name() {
    for raw in ["\"sideways\"", "\"\"", "\"Smart\"", "\"acme/sticky\""] {
        let error = serde_json::from_str::<RoutingStrategy>(raw)
            .expect_err("must not be read as a strategy");

        assert!(
            error.to_string().contains("unknown routing strategy"),
            "{raw}: {error}"
        );
    }
    // A strategy is a name; a number, a null or a list is not one, and is
    // refused rather than read as a missing field.
    for raw in ["1", "null", "[\"smart\"]", "{\"name\":\"smart\"}"] {
        assert!(
            serde_json::from_str::<RoutingStrategy>(raw).is_err(),
            "{raw} must be refused"
        );
    }
    // A field of a larger document is refused the same way.
    #[derive(serde::Deserialize)]
    struct Group {
        #[allow(dead_code)]
        routing: RoutingStrategy,
    }
    assert!(serde_json::from_value::<Group>(json!({"routing": "smart"})).is_ok());
    assert!(serde_json::from_value::<Group>(json!({"routing": "manual"})).is_err());
    assert!(serde_json::from_value::<Group>(json!({"routing": Value::Null})).is_err());
}

#[test]
fn smart_is_the_default() {
    assert_eq!(RoutingStrategy::default(), RoutingStrategy::Smart);
}
