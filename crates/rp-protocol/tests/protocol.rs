//! The four protocol names, as a consumer of the crate sees them.

use std::collections::BTreeMap;
use std::error::Error;

use rp_protocol::{UnknownProtocol, WireProtocol};

fn canonical(protocol: WireProtocol) -> &'static str {
    match protocol {
        WireProtocol::OpenAiChat => "openai-chat",
        WireProtocol::OpenAiResponses => "openai-responses",
        WireProtocol::AnthropicMessages => "anthropic-messages",
        WireProtocol::Gemini => "gemini",
    }
}

#[test]
fn every_protocol_has_its_documented_canonical_name() {
    assert_eq!(
        WireProtocol::ALL.map(canonical),
        [
            "openai-chat",
            "openai-responses",
            "anthropic-messages",
            "gemini"
        ]
    );
    assert_eq!(WireProtocol::ALL.len(), 4);
    assert_eq!(
        WireProtocol::ALL.map(WireProtocol::as_str),
        WireProtocol::NAMES
    );
    for protocol in WireProtocol::ALL {
        assert_eq!(protocol.as_str(), canonical(protocol));
        assert_eq!(protocol.to_string(), canonical(protocol));
    }
}

#[test]
fn canonical_names_parse_back_and_display_the_same() {
    for protocol in WireProtocol::ALL {
        assert_eq!(WireProtocol::parse(protocol.as_str()), Ok(protocol));
        assert_eq!(protocol.as_str().parse::<WireProtocol>(), Ok(protocol));
    }
}

#[test]
fn aliases_parse_to_the_protocol_that_lists_them() {
    for protocol in WireProtocol::ALL {
        for alias in protocol.aliases() {
            assert_eq!(
                WireProtocol::parse(alias),
                Ok(protocol),
                "alias {alias:?} of {protocol}"
            );
        }
    }
}

#[test]
fn no_spelling_is_shared_by_two_protocols() {
    let mut owners: BTreeMap<String, WireProtocol> = BTreeMap::new();
    for protocol in WireProtocol::ALL {
        for spelling in std::iter::once(protocol.as_str()).chain(protocol.aliases().iter().copied())
        {
            let key = spelling.to_ascii_lowercase();
            if let Some(first) = owners.insert(key.clone(), protocol) {
                assert_eq!(first, protocol, "spelling {key:?} claimed twice");
            }
        }
    }
    let expected: usize = WireProtocol::ALL
        .iter()
        .map(|protocol| 1 + protocol.aliases().len())
        .sum();
    assert_eq!(owners.len(), expected);
}

#[test]
fn surrounding_whitespace_and_ascii_case_are_ignored() {
    assert_eq!(
        WireProtocol::parse("  openai-chat  "),
        Ok(WireProtocol::OpenAiChat)
    );
    assert_eq!(
        WireProtocol::parse("OpenAI-Responses"),
        Ok(WireProtocol::OpenAiResponses)
    );
    assert_eq!(WireProtocol::parse("\tGEMINI\n"), Ok(WireProtocol::Gemini));
    assert_eq!(
        WireProtocol::parse("RESPONSES"),
        Ok(WireProtocol::OpenAiResponses)
    );
}

#[test]
fn a_wrong_protocol_string_is_an_error() {
    for wrong in [
        "",
        "   ",
        "gpt",
        "gpt-4o",
        "openai-chat-completion",
        "openai-chatx",
        "openai responses",
        "anthropic-message",
        "gemini-pro",
        "vertex",
        "/v1/messages",
        "openai_chat",
    ] {
        let error = WireProtocol::parse(wrong).expect_err(wrong);
        assert_eq!(error.input(), wrong);
        assert_eq!(WireProtocol::parse(wrong), Err(error));
    }
}

#[test]
fn the_error_names_the_input_and_every_canonical_name() {
    let error: UnknownProtocol = "gpt".parse::<WireProtocol>().unwrap_err();
    let message = error.to_string();
    assert!(message.contains("\"gpt\""), "{message}");
    for name in WireProtocol::NAMES {
        assert!(message.contains(name), "{message} lacks {name}");
    }
    assert!(error.source().is_none());
}

#[test]
fn serde_writes_the_canonical_name_and_reads_what_parse_accepts() {
    for protocol in WireProtocol::ALL {
        let json = serde_json::to_string(&protocol).expect("serialize");
        assert_eq!(json, format!("\"{}\"", protocol.as_str()));
        assert_eq!(
            serde_json::from_str::<WireProtocol>(&json).expect("deserialize"),
            protocol
        );
        for alias in protocol.aliases() {
            let json = format!("\"{alias}\"");
            assert_eq!(
                serde_json::from_str::<WireProtocol>(&json).expect(alias),
                protocol
            );
        }
    }
}

#[test]
fn serde_refuses_a_wrong_protocol_string() {
    let error = serde_json::from_str::<WireProtocol>("\"openai-chat-completion\"").unwrap_err();
    assert!(
        error.to_string().contains("openai-chat-completion"),
        "{error}"
    );
    assert!(serde_json::from_str::<WireProtocol>("\"gpt\"").is_err());
    assert!(serde_json::from_str::<WireProtocol>("7").is_err());
}

#[test]
fn a_protocol_inside_a_struct_round_trips() {
    #[derive(serde::Serialize, serde::Deserialize, PartialEq, Debug)]
    struct Key {
        name: String,
        protocol: WireProtocol,
    }

    let key = Key {
        name: "team".to_string(),
        protocol: WireProtocol::AnthropicMessages,
    };
    let json = serde_json::to_string(&key).expect("serialize");
    assert_eq!(json, r#"{"name":"team","protocol":"anthropic-messages"}"#);
    assert_eq!(
        serde_json::from_str::<Key>(&json).expect("deserialize"),
        key
    );
}
