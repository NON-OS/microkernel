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

use nonos_libc::mk_debug;
use nonos_policy_proto::Field;

use super::addr_route::{addr_route, Way};
use super::connect::is_direct;
use crate::protocol::E_BAD_ADDR;

/* Said once per refusal, without the address, which the log does not keep. */
const CONNECT_REFUSED: &[u8] = b"[SOCKETS] connect refused: the chosen network is not Direct, \
and neither anonymity network carries a datagram socket\n";
const LOCAL_REFUSED: &[u8] = b"[SOCKETS] connect refused: the chosen network is not Direct, \
and no Tor or Nym exit reaches a local or private address\n";

/// Whether the chosen network is Direct, asked afresh each time
/// (`is_direct` holds the rule).
pub fn direct_chosen() -> bool {
    is_direct(
        nonos_policy_client::lookup()
            .and_then(|port| nonos_policy_client::get_u8(port, Field::NetworkRoute)),
    )
}

/// Where a connect on a socket of this kind goes, said in the log when
/// refused (`addr_route` holds the rule).
pub fn connect_way(mixnet: bool, stream: bool, dest: Option<[u8; 4]>) -> Way {
    let way = addr_route(mixnet, stream, dest, direct_chosen);
    match way {
        Way::Refused(E_BAD_ADDR) => mk_debug(LOCAL_REFUSED.as_ptr(), LOCAL_REFUSED.len()),
        Way::Refused(_) => mk_debug(CONNECT_REFUSED.as_ptr(), CONNECT_REFUSED.len()),
        _ => 0,
    };
    way
}
