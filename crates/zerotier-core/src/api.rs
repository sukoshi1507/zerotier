// SPDX-License-Identifier: MIT
//! Client of the local ZeroTier service. Unlike the Python app that inspired this project, nothing is run through
//! `sudo zerotier-cli`: the service's own HTTP API (127.0.0.1:9993) is spoken directly, authenticated with the
//! user's copy of the auth token (`~/.zeroTierOneAuthToken`, see packaging/zerotier-setup).

use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// zerotier-one is not installed on this system.
    NotInstalled,
    /// No auth token could be read (the service may be missing, or the token not copied yet).
    NoToken,
    /// The service does not answer on 127.0.0.1:9993.
    Unreachable,
    /// The service refused the token (HTTP 401/403).
    Denied,
    /// Not a 16-digit hexadecimal network id.
    BadNetworkId,
    Other(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::NotInstalled => write!(f, "zerotier-one not installed"),
            Error::NoToken => write!(f, "no auth token"),
            Error::Unreachable => write!(f, "zerotier-one not running"),
            Error::Denied => write!(f, "token refused"),
            Error::BadNetworkId => write!(f, "invalid network id"),
            Error::Other(s) => write!(f, "{s}"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Node {
    pub address: String,
    pub online: bool,
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Network {
    pub nwid: String,
    pub name: String,
    /// OK, REQUESTING_CONFIGURATION, ACCESS_DENIED, NOT_FOUND, PORT_ERROR, CLIENT_TOO_OLD
    pub status: String,
    pub allow_managed: bool,
    pub addresses: Vec<String>,
}

/// What the application needs from the service; a fake implements it in the tests.
pub trait ZeroTier {
    fn node(&self) -> Result<Node, Error>;
    fn networks(&self) -> Result<Vec<Network>, Error>;
    /// Connect / disconnect without leaving the network (`allowManaged`).
    fn set_managed(&self, nwid: &str, allow: bool) -> Result<(), Error>;
    fn join(&self, nwid: &str) -> Result<(), Error>;
    fn leave(&self, nwid: &str) -> Result<(), Error>;
}

/// True when the zerotier-one service binary is on this system.
pub fn installed() -> bool {
    ["/usr/sbin/zerotier-one", "/usr/bin/zerotier-one", "/usr/local/sbin/zerotier-one", "/var/lib/zerotier-one"]
        .iter()
        .any(|p| Path::new(p).exists())
}

/// A network id is 16 hexadecimal digits.
pub fn valid_nwid(s: &str) -> bool {
    s.len() == 16 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn parse_node(body: &str) -> Result<Node, Error> {
    let v: Value = serde_json::from_str(body).map_err(|e| Error::Other(e.to_string()))?;
    Ok(Node {
        address: v["address"].as_str().unwrap_or("").to_owned(),
        online: v["online"].as_bool().unwrap_or(false),
        version: v["version"].as_str().unwrap_or("").to_owned(),
    })
}

pub fn parse_networks(body: &str) -> Result<Vec<Network>, Error> {
    let v: Value = serde_json::from_str(body).map_err(|e| Error::Other(e.to_string()))?;
    let list = v.as_array().ok_or_else(|| Error::Other("unexpected answer".into()))?;
    Ok(list
        .iter()
        .map(|n| Network {
            nwid: n["nwid"].as_str().or(n["id"].as_str()).unwrap_or("").to_owned(),
            name: n["name"].as_str().unwrap_or("").to_owned(),
            status: n["status"].as_str().unwrap_or("").to_owned(),
            allow_managed: n["allowManaged"].as_bool().unwrap_or(false),
            addresses: n["assignedAddresses"]
                .as_array()
                .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_owned)).collect())
                .unwrap_or_default(),
        })
        .collect())
}

/// Decodes a `Transfer-Encoding: chunked` body.
fn dechunk(mut body: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    while let Some(eol) = body.windows(2).position(|w| w == b"\r\n") {
        let size = std::str::from_utf8(&body[..eol]).ok().and_then(|s| usize::from_str_radix(s.trim(), 16).ok());
        let Some(size) = size.filter(|&s| s > 0 && eol + 2 + s <= body.len()) else { break };
        out.extend_from_slice(&body[eol + 2..eol + 2 + size]);
        body = body.get(eol + 2 + size + 2..).unwrap_or(&[]);
    }
    out
}

/// Splits a raw HTTP/1.x answer into (status code, body).
pub fn parse_response(raw: &[u8]) -> Result<(u16, String), Error> {
    let split = raw.windows(4).position(|w| w == b"\r\n\r\n").ok_or_else(|| Error::Other("bad answer".into()))?;
    let head = String::from_utf8_lossy(&raw[..split]).to_lowercase();
    let status = head.split_whitespace().nth(1).and_then(|s| s.parse().ok()).ok_or_else(|| Error::Other("bad status".into()))?;
    let body = &raw[split + 4..];
    let body = if head.contains("transfer-encoding: chunked") { dechunk(body) } else { body.to_vec() };
    Ok((status, String::from_utf8_lossy(&body).into_owned()))
}

pub struct LocalApi {
    token: String,
    addr: SocketAddr,
}

impl LocalApi {
    /// Token search order: `ZT_TOKEN`, `~/.zeroTierOneAuthToken` (what zerotier-cli itself reads), then the service's
    /// own file (root only, so usually unreadable for the device user).
    pub fn discover(home: &Path) -> Result<Self, Error> {
        let mut candidates: Vec<PathBuf> = vec![home.join(".zeroTierOneAuthToken")];
        candidates.push(PathBuf::from("/var/lib/zerotier-one/authtoken.secret"));
        let token = std::env::var("ZT_TOKEN").ok().filter(|t| !t.trim().is_empty()).or_else(|| {
            candidates.iter().find_map(|p| std::fs::read_to_string(p).ok()).map(|t| t.trim().to_owned()).filter(|t| !t.is_empty())
        });
        match token {
            Some(t) => Ok(Self::with_token(t)),
            None if installed() => Err(Error::NoToken),
            None => Err(Error::NotInstalled),
        }
    }

    pub fn with_token(token: String) -> Self {
        Self { token, addr: SocketAddr::from(([127, 0, 0, 1], 9993)) }
    }

    fn request(&self, method: &str, path: &str, body: Option<&Value>) -> Result<String, Error> {
        let mut s = TcpStream::connect_timeout(&self.addr, Duration::from_secs(2))
            .map_err(|_| if installed() { Error::Unreachable } else { Error::NotInstalled })?;
        let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
        let _ = s.set_write_timeout(Some(Duration::from_secs(5)));
        let payload = body.map(Value::to_string).unwrap_or_default();
        let req = format!(
            "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:9993\r\nX-ZT1-Auth: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
            self.token,
            payload.len()
        );
        s.write_all(req.as_bytes()).map_err(|e| Error::Other(e.to_string()))?;
        let mut raw = Vec::new();
        s.read_to_end(&mut raw).map_err(|e| Error::Other(e.to_string()))?;
        let (status, text) = parse_response(&raw)?;
        match status {
            200..=299 => Ok(text),
            401 | 403 => Err(Error::Denied),
            _ => Err(Error::Other(format!("HTTP {status}"))),
        }
    }
}

impl ZeroTier for LocalApi {
    fn node(&self) -> Result<Node, Error> {
        parse_node(&self.request("GET", "/status", None)?)
    }
    fn networks(&self) -> Result<Vec<Network>, Error> {
        parse_networks(&self.request("GET", "/network", None)?)
    }
    fn set_managed(&self, nwid: &str, allow: bool) -> Result<(), Error> {
        if !valid_nwid(nwid) {
            return Err(Error::BadNetworkId);
        }
        self.request("POST", &format!("/network/{nwid}"), Some(&json!({ "allowManaged": allow }))).map(|_| ())
    }
    fn join(&self, nwid: &str) -> Result<(), Error> {
        if !valid_nwid(nwid) {
            return Err(Error::BadNetworkId);
        }
        self.request("POST", &format!("/network/{nwid}"), Some(&json!({}))).map(|_| ())
    }
    fn leave(&self, nwid: &str) -> Result<(), Error> {
        if !valid_nwid(nwid) {
            return Err(Error::BadNetworkId);
        }
        self.request("DELETE", &format!("/network/{nwid}"), None).map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn network_ids() {
        assert!(valid_nwid("8056c2e21c000001"));
        assert!(!valid_nwid("8056c2e21c00000"));
        assert!(!valid_nwid("8056c2e21c00000g"));
    }

    #[test]
    fn parses_status_and_networks() {
        let n = parse_node(r#"{"address":"abcdef0123","online":true,"version":"1.14.2"}"#).unwrap();
        assert_eq!((n.address.as_str(), n.online, n.version.as_str()), ("abcdef0123", true, "1.14.2"));
        let nets = parse_networks(
            r#"[{"nwid":"8056c2e21c000001","name":"Earth","status":"OK","allowManaged":true,"assignedAddresses":["10.147.17.5/24"]},
                {"id":"8056c2e21c000002","status":"ACCESS_DENIED"}]"#,
        )
        .unwrap();
        assert_eq!(nets.len(), 2);
        assert_eq!(nets[0].addresses, ["10.147.17.5/24"]);
        assert_eq!(nets[1].nwid, "8056c2e21c000002");
        assert!(!nets[1].allow_managed);
        assert!(parse_networks("{}").is_err());
    }

    #[test]
    fn parses_plain_and_chunked_answers() {
        let plain = b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n{}";
        assert_eq!(parse_response(plain).unwrap(), (200, "{}".into()));
        let chunked = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n3\r\n[{}\r\n2\r\n]x\r\n0\r\n\r\n";
        assert_eq!(parse_response(chunked).unwrap(), (200, "[{}]x".into()));
        assert_eq!(parse_response(b"HTTP/1.1 401 Unauthorized\r\n\r\n").unwrap().0, 401);
        assert!(parse_response(b"garbage").is_err());
    }
}
