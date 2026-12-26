//! Connections. Only `https`, only to the internet, and without waiting forever.

use std::fmt;
use std::fs::File;
use std::io::{self, Read};
use std::net::{IpAddr, Ipv6Addr};
use std::time::Duration;

use gummi_core::WebAddress;
use ureq::config::Config;
use ureq::http::{HeaderMap, StatusCode, Uri};
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
use ureq::unversioned::resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver};
use ureq::unversioned::transport::{DefaultConnector, NextTimeout};
use ureq::{Agent, Body};

const CONNECT: Duration = Duration::from_secs(20);
/// Without receiving anything.
const SILENCE: Duration = Duration::from_secs(30);
/// For a short answer, from beginning to end.
const WHOLE_ANSWER: Duration = Duration::from_secs(60);
/// For someone to receive a whole file, or to read what is inside.
const LONG_WORK: Duration = Duration::from_secs(5 * 60);
const WHOLE_UPLOAD: Duration = Duration::from_secs(60 * 60);
const MAX_REDIRECTS: u32 = 5;
/// GitHub refuses requests without a name. It carries nothing about the person or the computer.
const USER_AGENT: &str = concat!("GummiHub/", env!("CARGO_PKG_VERSION"));

#[derive(Debug, thiserror::Error)]
pub enum WebError {
    #[error("cannot connect: {0}")]
    Offline(String),
    #[error("the server takes too long")]
    TimedOut,
    #[error("the server answered {0}")]
    Status(u16),
    #[error("the server asks to wait")]
    Limited { seconds: Option<u64> },
    #[error("it leads to an address that is not allowed")]
    Forbidden,
    #[error("the answer is too large")]
    TooLarge,
    #[error("the answer is not what was expected: {0}")]
    Unexpected(String),
}

/// Where connections can go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    Internet,
    /// Also this same computer without encryption. Only for tests.
    ThisComputer,
}

#[derive(Clone)]
pub struct Web {
    agent: Agent,
}

/// A whole answer, whatever it says.
pub struct Response {
    pub status: u16,
    pub bytes: Vec<u8>,
    /// Where what was asked for is.
    pub moved: Option<String>,
}

/// A short answer.
pub struct Answer {
    /// `None` if it is the same as the last time.
    pub text: Option<String>,
    pub etag: Option<String>,
}

impl Web {
    pub fn new(reach: Reach) -> Self {
        let tls = TlsConfig::builder()
            .provider(TlsProvider::NativeTls)
            .root_certs(RootCerts::PlatformVerifier)
            .build();
        let config = Config::builder()
            .https_only(reach == Reach::Internet)
            .tls_config(tls)
            .user_agent(USER_AGENT)
            .max_redirects(MAX_REDIRECTS)
            .http_status_as_error(false)
            .timeout_resolve(Some(CONNECT))
            .timeout_connect(Some(CONNECT))
            .timeout_recv_response(Some(SILENCE))
            .timeout_per_read(Some(SILENCE))
            .build();
        let resolver = Outside {
            reach,
            system: DefaultResolver::default(),
        };
        Self {
            agent: Agent::with_parts(config, DefaultConnector::new(), resolver),
        }
    }

    pub fn text(
        &self,
        address: &WebAddress,
        headers: &[(&str, &str)],
        etag: Option<&str>,
        limit: u64,
    ) -> Result<Answer, WebError> {
        let mut request = self.agent.get(address.as_str());
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        if let Some(etag) = etag {
            request = request.header("if-none-match", etag);
        }
        let limited = request.config().timeout_global(Some(WHOLE_ANSWER)).build();
        let mut response = limited.call()?;
        let etag = header(response.headers(), "etag").map(str::to_owned);
        if response.status() == StatusCode::NOT_MODIFIED {
            return Ok(Answer { text: None, etag });
        }
        refuse(response.status(), response.headers())?;
        let mut text = String::new();
        let mut body = response.body_mut().as_reader().take(limit + 1);
        body.read_to_string(&mut text).map_err(WebError::from)?;
        if text.len() as u64 > limit {
            return Err(WebError::TooLarge);
        }
        Ok(Answer {
            text: Some(text),
            etag,
        })
    }

    /// Talks to a server that knows the person. It is not followed anywhere else, so what is
    /// said to it stays there. Without `body` it only asks.
    pub fn talk(
        &self,
        address: &WebAddress,
        token: Option<&str>,
        body: Option<&str>,
        limit: u64,
    ) -> Result<Response, WebError> {
        let bearer = token.map(|token| format!("Bearer {token}"));
        let mut response = match body {
            Some(body) => {
                let mut request = self.agent.post(address.as_str());
                request = request.header("content-type", "application/json");
                if let Some(bearer) = &bearer {
                    request = request.header("authorization", bearer);
                }
                let limited = request.config().max_redirects(0);
                limited
                    .timeout_global(Some(WHOLE_ANSWER))
                    .build()
                    .send(body)?
            }
            None => {
                let mut request = self.agent.get(address.as_str());
                if let Some(bearer) = &bearer {
                    request = request.header("authorization", bearer);
                }
                let limited = request.config().max_redirects(0);
                limited.timeout_global(Some(WHOLE_ANSWER)).build().call()?
            }
        };
        whole(&mut response, limit)
    }

    /// Sends a file as it is.
    pub fn put(
        &self,
        address: &WebAddress,
        token: Option<&str>,
        file: &File,
        limit: u64,
    ) -> Result<Response, WebError> {
        let size = file.metadata()?.len();
        let mut request = self.agent.put(address.as_str());
        request = request
            .header("content-type", "application/octet-stream")
            .header("content-length", size.to_string());
        if let Some(token) = token {
            request = request.header("authorization", format!("Bearer {token}"));
        }
        let limited = request.config().max_redirects(0);
        let limited = limited.timeout_global(Some(WHOLE_UPLOAD));
        let mut response = limited
            .timeout_recv_response(Some(LONG_WORK))
            .timeout_per_read(Some(LONG_WORK))
            .build()
            .send(file)?;
        whole(&mut response, limit)
    }

    /// Asks a server that knows the person for something that takes a while.
    pub fn order(
        &self,
        address: &WebAddress,
        token: &str,
        limit: u64,
    ) -> Result<Response, WebError> {
        let request = self.agent.post(address.as_str());
        let request = request.header("authorization", format!("Bearer {token}"));
        let limited = request.config().max_redirects(0);
        let mut response = limited
            .timeout_recv_response(Some(LONG_WORK))
            .timeout_per_read(Some(LONG_WORK))
            .build()
            .send_empty()?;
        whole(&mut response, limit)
    }

    /// Asks a server that knows the person for a file. It is not followed anywhere else.
    pub fn own_file(
        &self,
        address: &WebAddress,
        token: Option<&str>,
    ) -> Result<ureq::http::Response<Body>, WebError> {
        let mut request = self.agent.get(address.as_str());
        request = request.header("accept-encoding", "identity");
        if let Some(token) = token {
            request = request.header("authorization", format!("Bearer {token}"));
        }
        let limited = request.config().max_redirects(0);
        Ok(limited.build().call()?)
    }

    /// Asks for a file from the byte `start`. `validator` makes the server send it whole if
    /// it is no longer the same.
    pub fn file(
        &self,
        address: &WebAddress,
        start: u64,
        validator: Option<&str>,
    ) -> Result<ureq::http::Response<Body>, WebError> {
        // The bytes have to be the ones that were published.
        let mut request = self.agent.get(address.as_str());
        request = request.header("accept-encoding", "identity");
        if start > 0 {
            request = request.header("range", format!("bytes={start}-"));
            if let Some(validator) = validator {
                request = request.header("if-range", validator);
            }
        }
        let response = request.call()?;
        if response.status() != StatusCode::RANGE_NOT_SATISFIABLE {
            refuse(response.status(), response.headers())?;
        }
        Ok(response)
    }
}

pub fn whole(response: &mut ureq::http::Response<Body>, limit: u64) -> Result<Response, WebError> {
    let moved = response.status() == StatusCode::TEMPORARY_REDIRECT;
    let moved = header(response.headers(), "location").filter(|_| moved);
    let moved = moved.map(str::to_owned);
    let mut bytes = Vec::new();
    let mut content = response.body_mut().as_reader().take(limit + 1);
    content.read_to_end(&mut bytes).map_err(WebError::from)?;
    if bytes.len() as u64 > limit {
        return Err(WebError::TooLarge);
    }
    Ok(Response {
        status: response.status().as_u16(),
        bytes,
        moved,
    })
}

pub fn header<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers.get(name)?.to_str().ok()
}

fn refuse(status: StatusCode, headers: &HeaderMap) -> Result<(), WebError> {
    if status.is_success() {
        return Ok(());
    }
    // GitHub answers 403 when there have been too many requests.
    let spent = header(headers, "x-ratelimit-remaining") == Some("0");
    let seconds = header(headers, "retry-after").and_then(|text| text.trim().parse().ok());
    if status == StatusCode::TOO_MANY_REQUESTS
        || (status == StatusCode::FORBIDDEN && (spent || seconds.is_some()))
    {
        return Err(WebError::Limited { seconds });
    }
    Err(WebError::Status(status.as_u16()))
}

impl From<ureq::Error> for WebError {
    fn from(error: ureq::Error) -> Self {
        match error {
            ureq::Error::StatusCode(status) => Self::Status(status),
            ureq::Error::Timeout(_) => Self::TimedOut,
            ureq::Error::RequireHttpsOnly(_) => Self::Forbidden,
            ureq::Error::Io(error) => error.into(),
            ureq::Error::HostNotFound
            | ureq::Error::ConnectionFailed
            | ureq::Error::NativeTls(_)
            | ureq::Error::Tls(_) => Self::Offline(error.to_string()),
            other => Self::Unexpected(other.to_string()),
        }
    }
}

impl From<io::Error> for WebError {
    fn from(error: io::Error) -> Self {
        // The errors of the connection come inside while the content is read.
        let inner = error.get_ref();
        if inner.is_some_and(|inner| inner.is::<NotOutside>()) {
            return Self::Forbidden;
        }
        if inner.is_some_and(|inner| inner.is::<ureq::Error>()) {
            return ureq::Error::from(error).into();
        }
        match error.kind() {
            io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock => Self::TimedOut,
            io::ErrorKind::InvalidData => Self::Unexpected(error.to_string()),
            _ => Self::Offline(error.to_string()),
        }
    }
}

#[derive(Debug)]
struct NotOutside;

impl fmt::Display for NotOutside {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the address is not on the internet")
    }
}

impl std::error::Error for NotOutside {}

/// Keeps a list written by someone else from making requests to the router, or to other
/// devices or programs of the person. The answer that is checked is the one that is used.
#[derive(Debug)]
struct Outside {
    reach: Reach,
    system: DefaultResolver,
}

impl Resolver for Outside {
    fn resolve(
        &self,
        uri: &Uri,
        config: &Config,
        timeout: NextTimeout,
    ) -> Result<ResolvedSocketAddrs, ureq::Error> {
        let found = self.system.resolve(uri, config, timeout)?;
        // The one that the person has set up can be in their own network.
        let is_proxy = config
            .proxy()
            .is_some_and(|proxy| Some(proxy.host()) == uri.host());
        let allowed = |ip: IpAddr| {
            is_proxy || is_public(ip) || (self.reach == Reach::ThisComputer && ip.is_loopback())
        };
        if found.iter().all(|address| allowed(address.ip())) {
            Ok(found)
        } else {
            Err(io::Error::other(NotOutside).into())
        }
    }
}

fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => {
            let [a, b, c, _] = ip.octets();
            let shared = a == 100 && (64..128).contains(&b);
            let reserved = a == 0 || a >= 240 || (a, b, c) == (192, 0, 0);
            !(ip.is_private()
                || ip.is_loopback()
                || ip.is_link_local()
                || ip.is_multicast()
                || ip.is_documentation()
                || shared
                || reserved)
        }
        IpAddr::V6(ip) => match embedded(ip) {
            Some(ip) => is_public(ip.into()),
            // All public addresses begin like this.
            None => ip.segments()[0] & 0xe000 == 0x2000 && ip.segments()[..2] != [0x2001, 0xdb8],
        },
    }
}

/// The IPv4 address that some IPv6 ones lead to.
fn embedded(ip: Ipv6Addr) -> Option<std::net::Ipv4Addr> {
    let s = ip.segments();
    let last = |high: u16, low: u16| {
        let ([a, b], [c, d]) = (high.to_be_bytes(), low.to_be_bytes());
        std::net::Ipv4Addr::new(a, b, c, d)
    };
    match s {
        [0x64, 0xff9b, 0, 0, 0, 0, high, low] => Some(last(high, low)),
        [0x2002, high, low, ..] => Some(last(high, low)),
        _ => ip.to_ipv4_mapped(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_cannot_lead_to_the_network_of_the_person() {
        for inside in [
            "127.0.0.1",
            "10.0.0.1",
            "172.16.5.4",
            "192.168.1.1",
            "169.254.169.254",
            "100.64.0.1",
            "0.0.0.0",
            "255.255.255.255",
            "::1",
            "::",
            "fe80::1",
            "fd00::1",
            "::ffff:192.168.1.1",
            "64:ff9b::7f00:1",
            "2002:c0a8:101::",
            "ff02::1",
        ] {
            assert!(!is_public(inside.parse().unwrap()), "{inside}");
        }
        // Some VPNs answer with addresses like the second one for every name.
        for outside in [
            "140.82.121.4",
            "198.18.0.7",
            "2606:50c0:8000::153",
            "::ffff:140.82.121.4",
        ] {
            assert!(is_public(outside.parse().unwrap()), "{outside}");
        }
        let web = Web::new(Reach::Internet);
        for refused in ["http://127.0.0.1:9/", "https://127.0.0.1:9/"] {
            let address = WebAddress::parse(refused).unwrap();
            let answer = web.text(&address, &[], None, 10);
            assert!(matches!(answer, Err(WebError::Forbidden)), "{refused}");
        }
    }
}
