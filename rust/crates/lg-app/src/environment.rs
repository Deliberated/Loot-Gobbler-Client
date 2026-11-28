//! Which game you play on: the live game (production) or the testing one, told by the game server's address. The
//! game servers of each are listed by their sites (`account/servers`, asked with your login token); a server in
//! neither list is not known (and played as the live game).
//!
//! On the testing game nothing is tracked for now: anything can be summoned there. What it plays is still told
//! apart, so it may get records of its own later.

use std::collections::BTreeSet;
use std::net::ToSocketAddrs;

/// Asked again at most this often while a server stays unknown.
const ASK_EVERY_MS: i64 = 10 * 60_000;
/// The game servers' port.
const GAME_PORT: u16 = 2050;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Env {
    /// Not in either list (yet): played as the live game.
    #[default]
    Unknown,
    Production,
    Testing,
}

#[derive(Debug, Default)]
pub struct Environment {
    /// The game server played on (its IPv4 address), once packets were seen.
    pub server: Option<[u8; 4]>,
    /// Which game that server is.
    pub env: Env,
    production: BTreeSet<[u8; 4]>,
    testing: BTreeSet<[u8; 4]>,
    asked_at: Option<i64>,
}

impl Environment {
    /// Packets to or from a game server. True when it is another one than before.
    pub fn server_seen(&mut self, ip: [u8; 4]) -> bool {
        if self.server == Some(ip) {
            return false;
        }
        self.server = Some(ip);
        self.env = self.judge();
        true
    }

    /// Whether the lists should be asked for (the server played on is in neither, and they were not asked lately).
    pub fn wants_lists(&self, now: i64) -> bool {
        self.server.is_some() && self.env == Env::Unknown && self.asked_at.is_none_or(|a| now - a >= ASK_EVERY_MS)
    }

    /// The sites' answers (None: refused): their servers kept, the server played on judged again.
    pub fn lists(&mut self, production: Option<&str>, testing: Option<&str>, now: i64) {
        self.asked_at = Some(now);
        if let Some(p) = production {
            self.production.extend(addresses(p));
        }
        if let Some(t) = testing {
            self.testing.extend(addresses(t));
        }
        // a server in both: the live game's
        self.testing.retain(|a| !self.production.contains(a));
        self.env = self.judge();
    }

    fn judge(&self) -> Env {
        match self.server {
            Some(s) if self.production.contains(&s) => Env::Production,
            Some(s) if self.testing.contains(&s) => Env::Testing,
            _ => Env::Unknown,
        }
    }

    /// On the testing game (nothing is tracked).
    pub fn testing(&self) -> bool {
        self.env == Env::Testing
    }

    /// The server played on, as text.
    pub fn server_text(&self) -> String {
        self.server.map_or("none".into(), |[a, b, c, d]| format!("{a}.{b}.{c}.{d}"))
    }
}

/// The servers' addresses in a site's list: each `<DNS>` an IPv4 address, or a name looked up.
pub fn addresses(xml: &str) -> Vec<[u8; 4]> {
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(i) = rest.find("<DNS>") {
        rest = &rest[i + 5..];
        let Some(j) = rest.find("</DNS>") else { break };
        let host = rest[..j].trim();
        rest = &rest[j..];
        if let Ok(ip) = host.parse::<std::net::Ipv4Addr>() {
            out.push(ip.octets());
        } else if !host.is_empty()
            && let Ok(found) = (host, GAME_PORT).to_socket_addrs()
        {
            out.extend(found.filter_map(|a| match a.ip() {
                std::net::IpAddr::V4(v) => Some(v.octets()),
                _ => None,
            }));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIVE: &str = "<Servers><Server><Name>USEast</Name><DNS>10.0.0.1</DNS><Lat>0</Lat></Server><Server><Name>EUWest</Name><DNS>10.0.0.2</DNS></Server></Servers>";
    const TEST: &str = "<Servers><Server><Name>Testing</Name><DNS>10.9.0.1</DNS></Server></Servers>";

    #[test]
    fn reads_the_addresses() {
        assert_eq!(addresses(LIVE), vec![[10, 0, 0, 1], [10, 0, 0, 2]]);
        assert!(addresses("<Error>Error.incorrectEmailOrPassword</Error>").is_empty());
    }

    #[test]
    fn tells_the_games_apart() {
        let mut e = Environment::default();
        assert!(!e.wants_lists(0), "no server yet");
        e.server_seen([10, 9, 0, 1]);
        assert_eq!(e.env, Env::Unknown);
        assert!(e.wants_lists(0));
        e.lists(Some(LIVE), Some(TEST), 0);
        assert!(e.testing());
        assert!(!e.wants_lists(1));
        // back on a live server: known at once
        assert!(e.server_seen([10, 0, 0, 2]));
        assert_eq!(e.env, Env::Production);
        // a server in neither: asked again only after a while
        e.server_seen([10, 5, 5, 5]);
        assert!(!e.wants_lists(60_000));
        assert!(e.wants_lists(ASK_EVERY_MS));
    }
}
