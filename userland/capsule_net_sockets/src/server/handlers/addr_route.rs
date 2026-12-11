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
//! mixnet and is never held here. Pure, so the host proofs hold it.

use crate::protocol::E_NO_TRANSPORT;

/// Where a connect goes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Way {
    /// Its own transport: net.tcp, net.udp, or net.nym for a mixnet socket.
    Direct,
    /// Through a tunnel to the chosen anonymity network.
    Tunnel,
    Refused(u16),
}

/// The way for a socket that is a mixnet one (`mixnet`) or a stream one
/// (`stream`); `direct` says whether the chosen network is Direct and is
/// asked only for a socket that is not a mixnet one.
pub fn addr_route(mixnet: bool, stream: bool, direct: impl FnOnce() -> bool) -> Way {
    if mixnet || direct() {
        Way::Direct
    } else if stream {
        Way::Tunnel
    } else {
        Way::Refused(E_NO_TRANSPORT)
    }
}
