//! The four wire protocols, with one stable name each.

use std::error::Error;
use std::fmt;
use std::str::FromStr;

use serde::de::{Deserialize, Deserializer};
use serde::ser::{Serialize, Serializer};

/// A wire protocol: the shape of a request body and of the reply, streamed
/// or not.
///
/// The variants are the four protocols the gateway translates between. The
/// canonical name ([`WireProtocol::as_str`]) is what [`Display`] prints and
/// what Serde writes, so it is safe to store in configuration and in logs; it
/// never changes. Older or shorter spellings are accepted on input through
/// [`WireProtocol::aliases`] and are never written back.
///
/// [`Display`]: fmt::Display
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum WireProtocol {
    /// OpenAI Chat Completions: `POST /v1/chat/completions`.
    OpenAiChat,
    /// OpenAI Responses: `POST /v1/responses`.
    OpenAiResponses,
    /// Anthropic Messages: `POST /v1/messages`.
    AnthropicMessages,
    /// Gemini `generateContent` / `streamGenerateContent`, on a path that
    /// names the model, so it has no static route (see [`Route`]).
    ///
    /// [`Route`]: crate::Route
    Gemini,
}

impl WireProtocol {
    /// Every protocol, in a stable order.
    pub const ALL: [WireProtocol; 4] = [
        Self::OpenAiChat,
        Self::OpenAiResponses,
        Self::AnthropicMessages,
        Self::Gemini,
    ];

    /// The canonical names, in the order of [`Self::ALL`].
    pub const NAMES: [&'static str; 4] = [
        "openai-chat",
        "openai-responses",
        "anthropic-messages",
        "gemini",
    ];

    /// The canonical name of this protocol.
    ///
    /// ```
    /// # use rp_protocol::WireProtocol;
    /// assert_eq!(WireProtocol::Gemini.as_str(), "gemini");
    /// ```
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::OpenAiChat => "openai-chat",
            Self::OpenAiResponses => "openai-responses",
            Self::AnthropicMessages => "anthropic-messages",
            Self::Gemini => "gemini",
        }
    }

    /// Other spellings [`Self::parse`] accepts, for configuration written
    /// against an older or shorter name. Never includes the canonical name,
    /// and no spelling is shared by two protocols.
    pub const fn aliases(self) -> &'static [&'static str] {
        match self {
            Self::OpenAiChat => &["openai", "chat", "chat-completions"],
            Self::OpenAiResponses => &["responses"],
            Self::AnthropicMessages => &["anthropic", "messages", "claude"],
            Self::Gemini => &["google-gemini"],
        }
    }

    /// Parses a protocol name, ignoring surrounding whitespace and ASCII
    /// case.
    ///
    /// ```
    /// # use rp_protocol::WireProtocol;
    /// assert_eq!(WireProtocol::parse(" Responses ").unwrap(), WireProtocol::OpenAiResponses);
    /// assert!(WireProtocol::parse("openai-chat-completion").is_err());
    /// ```
    pub fn parse(input: &str) -> Result<Self, UnknownProtocol> {
        let wanted = input.trim();
        for protocol in Self::ALL {
            if wanted.eq_ignore_ascii_case(protocol.as_str())
                || protocol
                    .aliases()
                    .iter()
                    .any(|alias| wanted.eq_ignore_ascii_case(alias))
            {
                return Ok(protocol);
            }
        }
        Err(UnknownProtocol {
            input: input.to_string(),
        })
    }
}

impl fmt::Display for WireProtocol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for WireProtocol {
    type Err = UnknownProtocol;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        Self::parse(input)
    }
}

impl Serialize for WireProtocol {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for WireProtocol {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct NameVisitor;

        impl serde::de::Visitor<'_> for NameVisitor {
            type Value = WireProtocol;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a wire protocol name")
            }

            fn visit_str<E: serde::de::Error>(self, name: &str) -> Result<WireProtocol, E> {
                WireProtocol::parse(name).map_err(E::custom)
            }
        }

        deserializer.deserialize_str(NameVisitor)
    }
}

/// The error [`WireProtocol::parse`] returns for a name it does not know.
///
/// ```
/// # use rp_protocol::WireProtocol;
/// let error = WireProtocol::parse("gpt").unwrap_err();
/// assert_eq!(error.input(), "gpt");
/// assert!(error.to_string().contains("openai-chat"));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownProtocol {
    input: String,
}

impl UnknownProtocol {
    /// The name that was given, exactly as it was given.
    pub fn input(&self) -> &str {
        &self.input
    }
}

impl fmt::Display for UnknownProtocol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "unknown wire protocol {:?} (expected one of: {})",
            self.input,
            WireProtocol::NAMES.join(", ")
        )
    }
}

impl Error for UnknownProtocol {}
