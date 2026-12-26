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

//! The chosen network of the person, as connect and listen ask it.

use nonos_libc::slice::bytes::debug_line;

use super::addr_route::{addr_route, Way};
use super::app_route::chosen_for;
use crate::protocol::E_BAD_ADDR;

/* Said once per refusal, without the address, which the log does not keep. */
const CONNECT_REFUSED: &[u8] = b"[SOCKETS] connect refused: the chosen network is not Direct, \
and neither anonymity network carries a datagram socket\n";
const LOCAL_REFUSED: &[u8] = b"[SOCKETS] connect refused: the chosen network is not Direct, \
and no Tor or Nym exit reaches a local or private address\n";

/// Whether the network `pid` leaves through is Direct: the route of its app
/// over the default of the person (app_route), asked afresh each time and
/// mapped by nonos_route_choice alone.
pub fn direct_chosen(pid: u32) -> bool {
    chosen_for(pid).choice.is_direct()
}

/// Where a connect by `pid` on a socket of this kind goes, said in the log
/// when refused (`addr_route` holds the rule). A devnet build lets a stream
/// to the RPC of the local test chain leave directly, as the client dials it;
/// a recon-lab-route build, the stream of the recon probe to its lab server.
pub fn connect_way(pid: u32, mixnet: bool, stream: bool, dest: Option<[u8; 4]>, port: u16) -> Way {
    #[cfg(feature = "devnet")]
    if stream && !mixnet && dest.is_some_and(|ip| nonos_route_link::is_devnet_rpc_at(ip, port)) {
        return Way::Direct;
    }
    #[cfg(feature = "recon-lab-route")]
    if let Some(way) = super::lab_route::lab_way(mixnet, stream, dest, port) {
        return way;
    }
    #[cfg(not(any(feature = "devnet", feature = "recon-lab-route")))]
    let _ = port;
    let way = addr_route(mixnet, stream, dest, || direct_chosen(pid));
    match way {
        Way::Refused(E_BAD_ADDR) => debug_line(LOCAL_REFUSED.as_ref()),
        Way::Refused(_) => debug_line(CONNECT_REFUSED.as_ref()),
        _ => 0,
    };
    way
}
