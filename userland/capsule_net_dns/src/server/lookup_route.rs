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
//! Whether a lookup may be sent upstream. net.dns asks its upstream server
//! over net.udp in the clear, so a lookup names the host to that server and
//! to the network path. It is answered only while the person chosen
//! network is Direct; under Nym or Tor, or with a policy store that does not
//! answer, it is refused with E_NOT_DIRECT before the cache or the network is
//! touched. A program on those routes reaches a host by name through
//! net.anon or net.nym, which resolve it at the exit. Every other op is not
//! held here. Pure, so the host proofs hold it.

use crate::protocol::{E_NOT_DIRECT, OP_RESOLVE_A, OP_RESOLVE_AAAA};

/// Ok when a request with `op` may be served; `direct` says whether the
/// chosen network is Direct and is asked only for a lookup.
pub fn lookup_route(op: u16, direct: impl FnOnce() -> bool) -> Result<(), u16> {
    if op != OP_RESOLVE_A && op != OP_RESOLVE_AAAA {
        return Ok(());
    }
    if direct() {
        Ok(())
    } else {
        Err(E_NOT_DIRECT)
    }
}
