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

//! Whether Tor can be used from here now, is still starting, or is
//! unavailable, and why: the rule, over plain facts, so the proofs hold it.
//!
//! A caller asking for a stream is told at once which of the three it is.
//! Before this, a bootstrap that could not finish answered "no directory yet"
//! for as long as the machine ran, and every caller that waited on it waited
//! for ever. The bootstrap itself never stops: an unavailable Tor keeps
//! trying, and is available again the moment it succeeds.

/// Why Tor is unavailable. The numbers are wire values (OP_STATUS, and the
/// body of E_UNAVAILABLE) and are never reused.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Why {
    /// net.core says the machine has no network.
    NetworkDown = 1,
    /// No directory authority answered.
    NoAuthority = 2,
    /// Authorities answered, but not enough of them signed what they served.
    NoQuorum = 3,
    /// The network requires a newer client than this one (a consensus
    /// method or a subprotocol this client does not speak).
    Outdated = 4,
    /// The directory is in hand, but no guard could be reached.
    NoGuard = 5,
    /// The directory in hand has expired and no newer one could be fetched.
    Stale = 6,
    /// A whole consensus is in hand and verified, but no path can be drawn
    /// from it: no relay may fill one of the three positions under its
    /// weights and the family and subnet rules (no_path_rule.rs). Not
    /// NoGuard: the guards may be there, and the reason would send a reader
    /// to look at the wrong thing.
    NoPath = 7,
}

impl Why {
    /// The word the serial marker and a log name it by.
    pub fn word(self) -> &'static [u8] {
        match self {
            Why::NetworkDown => b"network-down",
            Why::NoAuthority => b"no-authority",
            Why::NoQuorum => b"no-quorum",
            Why::Outdated => b"outdated",
            Why::NoGuard => b"no-guard",
            Why::Stale => b"stale",
            Why::NoPath => b"no-path",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Availability {
    /// Still bootstrapping, inside its deadline.
    Starting,
    /// A directory and a link to a guard: streams may be asked for.
    Up,
    Unavailable(Why),
}

/*
 * How long a cold start may take before callers are told Tor is unavailable.
 * A deadline, not a limit on trying: the bootstrap carries on behind it.
 */
pub const COLD_DEADLINE_SECONDS: u64 = 300;

/*
 * How long a directory in hand may go without a link to any guard. Three
 * guards are tried in that time at the link's own retry pace.
 */
pub const LINK_DEADLINE_SECONDS: u64 = 120;

/// What the rule is judged from. Times are the manager's whole seconds.
#[derive(Clone, Copy, Debug)]
pub struct Facts {
    /// When this bootstrap began: the first idle turn with net.tcp found.
    pub began: u64,
    pub now: u64,
    /// A directory is installed (Ready, or refreshing with one serving).
    pub directory: bool,
    pub valid_until: u64,
    pub link_up: bool,
    /// Since when a link has been wanted and not open; 0 when one is open
    /// or none is wanted yet.
    pub link_wanted_since: u64,
    /// The last thing that went wrong, if anything has.
    pub last: Option<Why>,
    /// A signed consensus said this client is too old.
    pub outdated: bool,
}

pub fn judge(f: &Facts) -> Availability {
    /* Said by a signed consensus: no deadline will change it. */
    if f.outdated {
        return Availability::Unavailable(Why::Outdated);
    }
    if f.directory {
        if f.now >= f.valid_until {
            /* Expired because every consensus since drew no path: say that. */
            let why = if f.last == Some(Why::NoPath) { Why::NoPath } else { Why::Stale };
            return Availability::Unavailable(why);
        }
        if f.link_up {
            return Availability::Up;
        }
        if f.link_wanted_since != 0
            && f.now.saturating_sub(f.link_wanted_since) >= LINK_DEADLINE_SECONDS
        {
            return Availability::Unavailable(Why::NoGuard);
        }
        return Availability::Starting;
    }
    /* Not begun (0) is the moment before the first idle turn: starting. */
    if f.began != 0 && f.now.saturating_sub(f.began) >= COLD_DEADLINE_SECONDS {
        return Availability::Unavailable(f.last.unwrap_or(Why::NoAuthority));
    }
    Availability::Starting
}
