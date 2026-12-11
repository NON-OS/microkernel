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

//! Which network the stream of a guest to an address outside the family leaves
//! through, read for every connection from the policy store default
//! network and which anonymity networks run, by nonos_route_link
//! `pick`, so a guest and every capsule holding Network cannot disagree:
//!
//! - Tor: the handle front of the net.anon, the host by name.
//! - Nym: net.socks5, a SOCKS5 CONNECT naming the host unresolved, as an
//!   the stream of the install goes (routed/nym.rs). Never net.sockets' mixnet
//!   socket, whose frames carry an address and so refuse every name.
//! - Direct: Nym as well. A guest runs a program nobody here wrote, and a
//!   direct socket would name this machine to whatever it reaches. That
//!   is deliberate.
//! - A default that cannot be read, or a network whose service has not
//!   registered yet: not yet. The open asks again until its time is up and
//!   is then refused (routed/retry.rs). An unread default never becomes Nym.
//!
//! No failure on one network is answered by trying another.

use super::{pick, Chosen, How, Route, TOR_DOWN};

/// The network a stream opens on, or waits for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Net {
    Tor,
    Nym,
    /// The default could not be read, so no network is known.
    Unread,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Path {
    /// the SOCKS front of net.socks5, at this port: the Nym mixnet, by name.
    Nym(u32),
    /// the handle front of net.anon, at this port: Tor.
    Tor(u32),
    /// Not yet, on this network, for this reason.
    Wait(Net, &'static str),
}

pub const UNREAD: &str = "the default network could not be read from the policy store";
pub const SOCKS_DOWN: &str = "net.socks5, which carries a program's streams, is not running";

/// The path for `chosen`, the choice of the person as nonos_route_choice maps it,
/// with `nym` and `anon` the ports of net.socks5 and net.anon, 0 for a
/// service that has not registered. A store that did not answer is waited
/// for, never taken as Nym.
pub fn path(chosen: Chosen, nym: u32, anon: u32) -> Path {
    if chosen.how == How::Unread {
        return Path::Wait(Net::Unread, UNREAD);
    }
    match pick(chosen, nym, anon) {
        Route::Anon(port) => Path::Tor(port),
        Route::Nym(port) => Path::Nym(port),
        Route::Direct if nym != 0 => Path::Nym(nym),
        Route::Direct => Path::Wait(Net::Nym, SOCKS_DOWN),
        Route::Down(why) if why == TOR_DOWN => Path::Wait(Net::Tor, why),
        Route::Down(why) => Path::Wait(Net::Nym, why),
    }
}
