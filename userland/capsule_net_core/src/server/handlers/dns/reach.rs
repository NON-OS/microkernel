// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! Whether a bound network leads past itself, judged only from the lookups
//! apps already ask: net.core sends nothing of its own to find out. A lease
//! with no gateway leads nowhere; a lookup no server answered, or a public
//! name answered with one of the network's own addresses (as a sign-in page
//! does), says no internet until a public address comes back. Kept free of
//! smoltcp so the host proofs include it unchanged.

/// What the network is known to reach, as `OP_REACH` sends it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reach {
    /// No lookup has ended on this lease yet.
    Unknown = 0,
    /// A public name came back with a public address.
    Out = 1,
    /// Connected, but nothing past the network answers.
    NoInternet = 2,
}

/// How one lookup ended.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    /// An address on the internet.
    Public,
    /// One of the network's own addresses for a public name.
    Captive,
    /// No server the lease named answered at all.
    Unanswered,
    /// A server answered: an address for a local name, or no address.
    Answered,
}

/// The lease a judgment belongs to: a new link or a new lease starts again.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Key {
    pub generation: u32,
    pub ip: [u8; 4],
    pub gw: [u8; 4],
}

/// What the lookups on one lease came to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Seen {
    key: Option<Key>,
    reach: Reach,
    /// A public name came back with one of the network's own addresses, and
    /// no public address has come back since.
    sign_in: bool,
}

impl Default for Seen {
    fn default() -> Self {
        Self::new()
    }
}

impl Seen {
    pub const fn new() -> Self {
        Seen { key: None, reach: Reach::Unknown, sign_in: false }
    }

    /// Take one lookup's end into the judgment of the lease `key`.
    pub fn note(&mut self, key: Key, outcome: Outcome) {
        if self.key != Some(key) {
            *self = Seen { key: Some(key), reach: Reach::Unknown, sign_in: false };
        }
        self.sign_in = match outcome {
            Outcome::Captive => self.reach != Reach::Out,
            Outcome::Public => false,
            _ => self.sign_in,
        };
        self.reach = match (outcome, self.reach) {
            (Outcome::Public, _) => Reach::Out,
            (Outcome::Unanswered, _) => Reach::NoInternet,
            (Outcome::Captive, Reach::Out) => Reach::Out,
            (Outcome::Captive, _) => Reach::NoInternet,
            (Outcome::Answered, r) => r,
        };
    }

    /// What the lease `key` is known to reach now.
    pub fn judge(&self, key: Key) -> Reach {
        if key.gw == [0; 4] {
            return Reach::NoInternet;
        }
        if self.key != Some(key) {
            return Reach::Unknown;
        }
        self.reach
    }

    /// Whether the lease `key` has no internet because the network answers
    /// public names itself, as a page asking the person to sign in does.
    /// Said only: nothing is opened, followed or sent for it.
    pub fn wants_sign_in(&self, key: Key) -> bool {
        self.judge(key) == Reach::NoInternet && self.key == Some(key) && self.sign_in
    }
}

/// How a lookup of `name` that came back with `ip` ended.
pub fn outcome(name: &[u8], ip: [u8; 4]) -> Outcome {
    if own_address(ip) && !local_name(name) {
        Outcome::Captive
    } else if own_address(ip) {
        Outcome::Answered
    } else {
        Outcome::Public
    }
}

/// An address no host on the internet has: private, shared, link-local,
/// loopback or unspecified.
pub fn own_address(ip: [u8; 4]) -> bool {
    matches!(ip, [10, ..] | [127, ..] | [0, ..] | [192, 168, ..] | [169, 254, ..])
        || (ip[0] == 172 && (16..32).contains(&ip[1]))
        || (ip[0] == 100 && (64..128).contains(&ip[1]))
}

/// A name only the network itself could answer: one label, or a suffix kept
/// for home and office networks.
pub fn local_name(name: &[u8]) -> bool {
    let name = name.strip_suffix(b".").unwrap_or(name);
    if !name.contains(&b'.') {
        return true;
    }
    const LOCAL: [&[u8]; 6] =
        [b".local", b".lan", b".home", b".home.arpa", b".internal", b".localdomain"];
    LOCAL
        .iter()
        .any(|s| name.len() > s.len() && name[name.len() - s.len()..].eq_ignore_ascii_case(s))
}
