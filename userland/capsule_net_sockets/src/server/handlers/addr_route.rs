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

//! Whether a connect by address may open a path of its own. A stream or
//! datagram socket goes straight to net.tcp or net.udp, outside every
//! anonymity network, so it may connect only while the person chosen
//! network is Direct. Under Nym or Tor, or with a policy store that does not
//! answer, it is refused as having no transport, as a listener is
//! (listen_route.rs); an application reaches the network on those routes
//! through net.anon or net.nym (nonos_route_link), and net.anon and net.nym
//! reach their relays through net.tcp, not through this service. A mixnet
//! the frames of the socket cross the Nym mixnet, so it is never held here.
//!
//! A connect by name is held earlier, by host_target.rs, before any lookup.
//! Pure, so the host proofs hold it.

use crate::protocol::E_NO_TRANSPORT;

/// Ok when a connect may proceed. `mixnet` says whether the socket is a
/// mixnet socket; `direct` says whether the chosen network is Direct and is
/// asked only for a socket that is not.
pub fn addr_route(mixnet: bool, direct: impl FnOnce() -> bool) -> Result<(), u16> {
    if mixnet || direct() {
        Ok(())
    } else {
        Err(E_NO_TRANSPORT)
    }
}
