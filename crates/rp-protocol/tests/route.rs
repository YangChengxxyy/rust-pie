//! Static route recognition, as a consumer of the crate sees it.

use std::error::Error;

use rp_protocol::{Route, UnknownRoute, WireProtocol};

#[test]
fn each_route_answers_with_and_without_the_v1_prefix() {
    let expected = [
        (
            Route::ChatCompletions,
            "/v1/chat/completions",
            "/chat/completions",
        ),
        (Route::Responses, "/v1/responses", "/responses"),
        (Route::Messages, "/v1/messages", "/messages"),
    ];
    assert_eq!(Route::ALL.len(), expected.len());
    for (route, prefixed, unprefixed) in expected {
        assert_eq!(route.canonical_path(), prefixed);
        assert_eq!(route.unprefixed_path(), unprefixed);
        assert_eq!(*route.paths(), [prefixed, unprefixed]);
        assert_eq!(Route::from_path(prefixed), Ok(route));
        assert_eq!(Route::from_path(unprefixed), Ok(route));
    }
}

#[test]
fn each_route_names_its_protocol() {
    assert_eq!(Route::ChatCompletions.protocol(), WireProtocol::OpenAiChat);
    assert_eq!(Route::Responses.protocol(), WireProtocol::OpenAiResponses);
    assert_eq!(Route::Messages.protocol(), WireProtocol::AnthropicMessages);
    for route in Route::ALL {
        assert_eq!(Route::for_protocol(route.protocol()), Some(route));
    }
    assert_eq!(Route::for_protocol(WireProtocol::Gemini), None);
}

#[test]
fn a_query_string_or_fragment_does_not_hide_a_route() {
    assert_eq!(
        Route::from_path("/v1/chat/completions?stream=true"),
        Ok(Route::ChatCompletions)
    );
    assert_eq!(
        Route::from_path("/responses?previous_response_id=abc"),
        Ok(Route::Responses)
    );
    assert_eq!(Route::from_path("/v1/messages#frag"), Ok(Route::Messages));
    assert_eq!(Route::from_path("/messages?"), Ok(Route::Messages));
}

#[test]
fn an_unknown_path_is_told_apart_from_a_route() {
    for unknown in [
        "",
        "/",
        "/v1",
        "/v1/",
        "/chat",
        "/completions",
        "/chat/completions/extra",
        "/v1/chat/completions/",
        "/v1/chat/completion",
        "/v1/chat/completionss",
        "/v2/chat/completions",
        "/v1beta/chat/completions",
        "/V1/chat/completions",
        "/v1/Responses",
        "v1/messages",
        "/v1/messages/../responses",
        "/v1beta/models/gemini-2.5-pro:streamGenerateContent",
        "/v1/embeddings",
        "/health",
    ] {
        let error = Route::from_path(unknown).expect_err(unknown);
        assert_eq!(error.path(), unknown);
        assert!(Route::from_path(unknown).is_err());
    }
}

#[test]
fn the_error_keeps_the_path_it_was_given() {
    let error: UnknownRoute = Route::from_path("/v2/chat/completions?stream=true").unwrap_err();
    assert_eq!(error.path(), "/v2/chat/completions?stream=true");
    let message = error.to_string();
    assert!(
        message.contains("\"/v2/chat/completions?stream=true\""),
        "{message}"
    );
    assert!(error.source().is_none());
}

#[test]
fn routes_have_distinct_short_names_and_print_their_prefixed_path() {
    let names: Vec<&str> = Route::ALL.iter().map(|route| route.as_str()).collect();
    assert_eq!(names, ["chat-completions", "responses", "messages"]);
    for route in Route::ALL {
        assert_eq!(route.to_string(), route.canonical_path());
    }
}
