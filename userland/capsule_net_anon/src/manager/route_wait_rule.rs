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

//! Whether the directory waits for the chosen route, as a pure rule. net.core
//! lets net.anon open a connection only while Tor or Direct is the chosen
//! route (capsule_net_core listeners/gate.rs, carrier). On Nym every connect
//! to an authority is refused there at once, and a sweep after a sweep would
//! ask every authority for nothing and say so each time. A sweep refused by
//! the route and by nothing else waits instead, reading the route now and
//! then, and the directory is asked again once the route carries net.anon.
//!
//! No crate paths here, so the host proofs mount this file as it is.

/// net.tcp's answer to a connect the chosen route does not let this caller
/// open (capsule_net_core protocol/tcp.rs, E_REFUSED).
pub const ROUTE_REFUSED: u16 = 14;

/// How often a waiting directory reads the route, in the manager's seconds.
pub const READ_EVERY_SECONDS: u64 = 2;

/// Whether `errno`, a net.anon call error, is net.tcp refusing for the route.
/// `offset` is what a call adds to a service errno (tcp_client errno.rs).
pub const fn route_refused(errno: u16, offset: u16) -> bool {
    errno == offset + ROUTE_REFUSED
}

/// Whether the chosen route lets net.anon connect: Tor, which it carries, or
/// Direct, on which anyone may (gate.rs, carrier).
pub const fn carries(tor: bool, direct: bool) -> bool {
    tor || direct
}

/// Whether a sweep that ended with `held` certificates waits for the route:
/// none held, a connect refused for the route, and none accepted, so nothing
/// but the route stood in the way.
pub const fn waits(held: usize, refused: bool, accepted: bool) -> bool {
    held == 0 && refused && !accepted
}

/// What one turn of the directory does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    /// Not waiting: the bootstrap goes on as it would.
    Go,
    /// Waiting, and the route was not read this turn.
    Hold,
    /// Waiting, the route read and still not carried.
    StillHeld,
    /// Waiting, and the route now carries net.anon: ask the directory again.
    Wake,
}

/// The turn of a directory that is `waiting`, last read the route at
/// `read_at` and is at `now`; `carried` reads the route, and is asked only
/// once READ_EVERY_SECONDS have passed.
pub fn turn(waiting: bool, read_at: u64, now: u64, carried: impl FnOnce() -> bool) -> Turn {
    if !waiting {
        return Turn::Go;
    }
    if now < read_at.saturating_add(READ_EVERY_SECONDS) {
        return Turn::Hold;
    }
    if carried() {
        Turn::Wake
    } else {
        Turn::StillHeld
    }
}
