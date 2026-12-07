//! Static HTTP routes and the protocol each one speaks.

use std::error::Error;
use std::fmt;

use crate::protocol::WireProtocol;

/// A static gateway route: an HTTP path that names one wire protocol.
///
/// Each route is served with and without the `/v1` prefix, so a client that
/// points at the gateway's root and one that points at a vendor-style `/v1`
/// base both reach it. The match is exact: a trailing slash, another prefix
/// or a different case is not a route.
///
/// Gemini is absent on purpose: its path names the model
/// (`/v1beta/models/{model}:streamGenerateContent`), so it has no static
/// path and [`Route::for_protocol`] returns `None` for it.
///
/// ```
/// # use rp_protocol::Route;
/// let route = Route::from_path("/chat/completions?stream=true").unwrap();
/// assert_eq!(route, Route::ChatCompletions);
/// assert_eq!(route.canonical_path(), "/v1/chat/completions");
/// assert!(Route::from_path("/v2/chat/completions").is_err());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Route {
    /// `/v1/chat/completions` or `/chat/completions`.
    ChatCompletions,
    /// `/v1/responses` or `/responses`.
    Responses,
    /// `/v1/messages` or `/messages`.
    Messages,
}

impl Route {
    /// Every static route, in a stable order.
    pub const ALL: [Route; 3] = [Self::ChatCompletions, Self::Responses, Self::Messages];

    /// The protocol a request on this route is written in.
    pub const fn protocol(self) -> WireProtocol {
        match self {
            Self::ChatCompletions => WireProtocol::OpenAiChat,
            Self::Responses => WireProtocol::OpenAiResponses,
            Self::Messages => WireProtocol::AnthropicMessages,
        }
    }

    /// A short name for logs and metrics, distinct from the path.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ChatCompletions => "chat-completions",
            Self::Responses => "responses",
            Self::Messages => "messages",
        }
    }

    /// The prefixed path, the one a client of a `/v1` base URL sends.
    pub const fn canonical_path(self) -> &'static str {
        match self {
            Self::ChatCompletions => "/v1/chat/completions",
            Self::Responses => "/v1/responses",
            Self::Messages => "/v1/messages",
        }
    }

    /// The same route without the `/v1` prefix.
    pub const fn unprefixed_path(self) -> &'static str {
        match self {
            Self::ChatCompletions => "/chat/completions",
            Self::Responses => "/responses",
            Self::Messages => "/messages",
        }
    }

    /// Both paths this route answers on: prefixed first.
    pub const fn paths(self) -> &'static [&'static str] {
        match self {
            Self::ChatCompletions => &["/v1/chat/completions", "/chat/completions"],
            Self::Responses => &["/v1/responses", "/responses"],
            Self::Messages => &["/v1/messages", "/messages"],
        }
    }

    /// The route a protocol is served on, or `None` for a protocol with no
    /// static path.
    pub const fn for_protocol(protocol: WireProtocol) -> Option<Route> {
        match protocol {
            WireProtocol::OpenAiChat => Some(Self::ChatCompletions),
            WireProtocol::OpenAiResponses => Some(Self::Responses),
            WireProtocol::AnthropicMessages => Some(Self::Messages),
            WireProtocol::Gemini => None,
        }
    }

    /// Recognises a request path.
    ///
    /// A query string (`?…`) and a fragment (`#…`) are ignored; everything
    /// before them must match one of [`Self::paths`] exactly. An unknown
    /// path is an [`UnknownRoute`], which keeps it apart from a known route
    /// with a body the gateway refuses.
    pub fn from_path(path: &str) -> Result<Route, UnknownRoute> {
        let wanted = path.split(['?', '#']).next().unwrap_or(path);
        for route in Self::ALL {
            if route.paths().contains(&wanted) {
                return Ok(route);
            }
        }
        Err(UnknownRoute {
            path: path.to_string(),
        })
    }
}

impl fmt::Display for Route {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.canonical_path())
    }
}

/// The error [`Route::from_path`] returns for a path it does not serve.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownRoute {
    path: String,
}

impl UnknownRoute {
    /// The path that was given, exactly as it was given, query included.
    pub fn path(&self) -> &str {
        &self.path
    }
}

impl fmt::Display for UnknownRoute {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "no static route for path {:?}", self.path)
    }
}

impl Error for UnknownRoute {}
