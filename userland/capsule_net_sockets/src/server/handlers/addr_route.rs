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
//! How a connect leaves, decided before anything is sent. A stream or
//! datagram socket reaches net.tcp or net.udp directly only while the
//! the chosen network of person is Direct. Off Direct, or with a policy store
//! that does not answer, a stream is carried through a tunnel this service
//! opens through net.anon (Tor) or net.socks5 (Nym) (tunnel/), and a
//! datagram socket is refused as having no transport, since neither proxy
//! carries datagrams. net.anon and net.nym reach their relays through
//! net.tcp, not through this service. A mixnet socket crosses the Nym
//! mixnet and is never held here. A stream to this host or its own
//! networks (local_dest.rs) is refused off Direct with BAD_ADDR rather than
//! tunnelled: no exit can reach it. A datagram to 127.0.0.0/8 is loopback,
//! whatever the chosen network. Pure, so the host proofs hold it.

use super::local_dest::local_only;
use crate::protocol::{E_BAD_ADDR, E_NO_TRANSPORT};

/// Where a connect goes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Way {
    /// Its own transport: net.tcp, net.udp, or net.nym for a mixnet socket.
    Direct,
    /// Through a tunnel to the chosen anonymity network.
    Tunnel,
    /// To a socket on this machine, carried by this service (loopback/):
    /// nothing leaves, so no network is chosen.
    Loopback,
    Refused(u16),
}

/// The way for a socket that is a mixnet one (`mixnet`) or a stream one
/// (`stream`), to `dest` when it is an address (None for a name); `direct`
/// says whether the chosen network is Direct and is asked only for a
/// socket that is not a mixnet one.
pub fn addr_route(
    mixnet: bool,
    stream: bool,
    dest: Option<[u8; 4]>,
    direct: impl FnOnce() -> bool,
) -> Way {
    if !mixnet && !stream && dest.is_some_and(crate::loopback::is_loopback) {
        Way::Loopback
    } else if mixnet || direct() {
        Way::Direct
    } else if !stream {
        Way::Refused(E_NO_TRANSPORT)
    } else if dest.is_some_and(local_only) {
        Way::Refused(E_BAD_ADDR)
    } else {
        Way::Tunnel
    }
}
