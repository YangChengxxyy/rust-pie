//! Where the gateway listens.

use std::fmt;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::str::FromStr;

use thiserror::Error;

/// The port rust-pie's gateway listens on when nothing says otherwise.
///
/// The baseline magpie uses 3425; rust-pie keeps off it so a development
/// gateway never takes the port of a magpie that is already running.
pub const DEFAULT_PORT: u16 = 3426;

/// The address the gateway listens on by default: loopback, on
/// [`DEFAULT_PORT`].
pub const DEFAULT_ADDR: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), DEFAULT_PORT);

/// What is wrong with a listen address.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ConfigError {
    /// The text is not an `ip:port` address. IPv6 is written in brackets,
    /// as in `[::1]:3426`; a host name is not accepted, since the address
    /// is bound as it is written.
    #[error("the gateway's listen address must look like 127.0.0.1:3426 or [::1]:3426, not {0:?}")]
    Unparsable(String),
}

/// The gateway's listen address.
///
/// Every port a `SocketAddr` can hold is kept as it is given: port 0 asks
/// the operating system for a port of its own choosing, which a test that
/// only needs a listener uses, and a port below 1024 is the user's own
/// choice to make, with whatever rights binding it needs. Whether the
/// address can actually be bound is for the bind to say.
///
/// ```
/// use std::net::SocketAddr;
///
/// use rp_gateway::GatewayConfig;
///
/// let config = GatewayConfig::default();
/// assert_eq!(config.listen_addr(), "127.0.0.1:3426".parse::<SocketAddr>().unwrap());
/// assert!(config.is_loopback());
///
/// let lan = GatewayConfig::parse("0.0.0.0:9000").unwrap();
/// assert!(!lan.is_loopback());
///
/// // every port is kept, 0 and the privileged ones included
/// assert_eq!(GatewayConfig::parse("127.0.0.1:0").unwrap().port(), 0);
/// assert_eq!(GatewayConfig::parse("127.0.0.1:80").unwrap().port(), 80);
///
/// // text that is not an address is refused
/// assert!(GatewayConfig::parse("localhost:3426").is_err());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GatewayConfig {
    addr: SocketAddr,
}

impl GatewayConfig {
    /// A configuration listening on `addr`.
    pub fn new(addr: SocketAddr) -> Self {
        Self { addr }
    }

    /// A configuration listening on the address `text` names, as
    /// `127.0.0.1:3426` or `[::1]:3426`.
    pub fn parse(text: &str) -> Result<Self, ConfigError> {
        text.parse()
    }

    /// The address to bind.
    pub fn listen_addr(&self) -> SocketAddr {
        self.addr
    }

    /// The port of [`Self::listen_addr`].
    pub fn port(&self) -> u16 {
        self.addr.port()
    }

    /// The IP of [`Self::listen_addr`].
    pub fn ip(&self) -> IpAddr {
        self.addr.ip()
    }

    /// Whether the gateway listens on loopback, and so is reachable from
    /// this computer only. A caller that is not on this computer needs a
    /// gateway key whatever the address; this says whether such a caller
    /// can reach the gateway at all.
    pub fn is_loopback(&self) -> bool {
        self.addr.ip().is_loopback()
    }

    /// The same address on another port.
    pub fn with_port(self, port: u16) -> Self {
        Self::new(SocketAddr::new(self.addr.ip(), port))
    }
}

impl Default for GatewayConfig {
    /// Loopback, on [`DEFAULT_PORT`].
    fn default() -> Self {
        Self { addr: DEFAULT_ADDR }
    }
}

impl FromStr for GatewayConfig {
    type Err = ConfigError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        SocketAddr::from_str(text)
            .map(Self::new)
            .map_err(|_| ConfigError::Unparsable(text.to_owned()))
    }
}

impl fmt::Display for GatewayConfig {
    /// The listen address, as [`GatewayConfig::parse`] reads it back.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.addr)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_listens_on_loopback_at_the_development_port() {
        let config = GatewayConfig::default();
        assert_eq!(config.listen_addr(), DEFAULT_ADDR);
        assert_eq!(config.port(), 3426);
        assert_eq!(config.ip(), IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)));
        assert!(config.is_loopback());
        assert_eq!(config.to_string(), "127.0.0.1:3426");
    }

    #[test]
    fn the_default_port_is_not_the_baseline_port() {
        assert_eq!(DEFAULT_PORT, 3426);
        assert_ne!(DEFAULT_PORT, 3425);
        assert_eq!(DEFAULT_ADDR.port(), DEFAULT_PORT);
    }

    #[test]
    fn parses_ipv4_and_ipv6_addresses() {
        let v4 = GatewayConfig::parse("127.0.0.1:3426").unwrap();
        assert_eq!(v4, GatewayConfig::default());

        let v6 = GatewayConfig::parse("[::1]:3426").unwrap();
        assert_eq!(v6.listen_addr().to_string(), "[::1]:3426");
        assert!(v6.is_loopback());

        let lan = GatewayConfig::parse("0.0.0.0:8080").unwrap();
        assert_eq!(lan.port(), 8080);
        assert!(!lan.is_loopback());
    }

    #[test]
    fn every_port_an_address_can_hold_is_kept() {
        // 0 lets the operating system choose the port, which a test that
        // only needs a listener asks for; the ports below 1024 are the
        // user's own choice, made with whatever rights binding them needs
        for port in [0, 1, 80, 443, 1023, 1024, 3426, 65535] {
            let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port);
            let config = GatewayConfig::new(addr);
            assert_eq!(config.listen_addr(), addr);
            assert_eq!(config.port(), port);
            assert_eq!(GatewayConfig::parse(&addr.to_string()).unwrap(), config);
        }
    }

    #[test]
    fn display_reads_back_as_the_same_configuration() {
        for text in ["127.0.0.1:3426", "[::1]:9000", "192.168.1.10:65535"] {
            let config = GatewayConfig::parse(text).unwrap();
            assert_eq!(config.to_string(), text);
            assert_eq!(GatewayConfig::parse(&config.to_string()).unwrap(), config);
        }
    }

    #[test]
    fn text_that_is_not_an_address_is_refused() {
        for text in [
            "",
            "   ",
            "127.0.0.1",
            "3426",
            "localhost:3426",
            "127.0.0.1:",
            ":3426",
            "127.0.0.1:http",
            "127.0.0.1:3426:1",
            "999.0.0.1:3426",
            "127.0.0.1:70000",
            "::1:3426",
        ] {
            assert_eq!(
                GatewayConfig::parse(text),
                Err(ConfigError::Unparsable(text.to_owned())),
                "{text:?} was taken as an address"
            );
        }
    }

    #[test]
    fn with_port_keeps_the_address() {
        let v6 = GatewayConfig::parse("[::1]:3426").unwrap();
        assert_eq!(v6.with_port(4096).to_string(), "[::1]:4096");
        assert_eq!(v6.with_port(0).port(), 0);
        assert_eq!(v6.with_port(80).port(), 80);
        assert_eq!(v6.with_port(65535).port(), 65535);
        // the value it was called on is a plain copy: nothing to undo
        assert_eq!(v6.to_string(), "[::1]:3426");
    }

    #[test]
    fn the_error_says_what_is_wrong() {
        assert_eq!(
            ConfigError::Unparsable("localhost:3426".to_owned()).to_string(),
            "the gateway's listen address must look like 127.0.0.1:3426 or [::1]:3426, not \"localhost:3426\""
        );
    }
}
