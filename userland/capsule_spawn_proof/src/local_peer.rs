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

//! Why a check against a peer on the host of QEMU (10.0.2.2) did not connect.
//! Off Direct, net.sockets refuses a stream to a local or private address
//! with BAD_ADDR, which std reports as AddrNotAvailable: no Tor or Nym exit
//! reaches the network of this machine (capsule_net_sockets local_dest.rs).
//! Those checks then say SKIP for that reason rather than for a missing peer.

use std::io::{Error, ErrorKind};
use std::net::SocketAddr;

/// The reason a SKIP line gives for a connect to `peer` that failed with `e`.
pub fn why(peer: SocketAddr, e: &Error) -> String {
    if e.kind() == ErrorKind::AddrNotAvailable {
        format!("off Direct, local peer {peer}: no Tor or Nym exit reaches it")
    } else {
        format!("no peer at {peer}: {e}")
    }
}
