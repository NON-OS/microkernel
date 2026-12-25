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

#[path = "availability_why.rs"]
mod why;
pub use why::Why;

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

/*
 * How long every connect may be refused for want of a link or an address
 * before callers are told the network is down, deadline or not: no cable
 * and no Wi-Fi is not a slow start, and a page should not wait minutes to
 * say so. Long enough for a link that is coming up to get its address.
 */
pub const DOWN_SECONDS: u64 = 15;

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
    /// Since when the connects tried have been refused for want of a link
    /// or an address (`down_since`); 0 once one is not.
    pub down_since: u64,
}

/// Since when the network has been down, after a connect at `now` that was
/// (`down`) or was not refused for want of a link or an address, `was`
/// being what it was before: kept while it stays down, 0 once it is not.
pub fn down_since(was: u64, down: bool, now: u64) -> u64 {
    match (down, was) {
        (false, _) => 0,
        (true, 0) => now.max(1),
        (true, since) => since,
    }
}

pub fn judge(f: &Facts) -> Availability {
    /* Said by a signed consensus: no deadline will change it. */
    if f.outdated {
        return Availability::Unavailable(Why::Outdated);
    }
    if !f.link_up && f.down_since != 0 && f.now.saturating_sub(f.down_since) >= DOWN_SECONDS {
        return Availability::Unavailable(Why::NetworkDown);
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
