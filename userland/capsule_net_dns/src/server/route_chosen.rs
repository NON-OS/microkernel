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
//! The chosen network of the person, as a lookup asks it (`lookup_route` holds
//! the rule). A store that does not answer is not Direct.

use nonos_libc::mk_debug;
use nonos_policy_proto::{route, Field};

use super::lookup_route::lookup_route;

/* Said once per refusal, without the name, which the log does not keep. */
const REFUSED: &[u8] = b"[DNS] lookup refused: the chosen network is not Direct, \
and the name would be sent to the resolver in the clear\n";

fn direct_chosen() -> bool {
    nonos_policy_client::lookup()
        .and_then(|port| nonos_policy_client::get_u8(port, Field::NetworkRoute))
        == Some(route::DIRECT)
}

/// Whether a request with `op` may be served, said in the log when refused.
pub fn lookup_allowed(op: u16) -> Result<(), u16> {
    lookup_route(op, direct_chosen).inspect_err(|_| {
        mk_debug(REFUSED.as_ptr(), REFUSED.len());
    })
}
