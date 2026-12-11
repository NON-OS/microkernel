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

//! D11: NOX on the chain runs its final implementation, NONOS_NOX_FINAL, with
//! no blacklist, pause or upgrade left. The pin of the token in
//! nonos_nox_config names the proxy, the implementation and its code;
//! final_pin.rs reads and compares them.

use nonos_nox_config::{deployed, Contract};
use nonos_settle_proto::{view, view_calldata, EINVAL, ENOENT};

use super::final_pin::{final_answered, final_reads};
use crate::keccak::keccak;
use crate::net::Rpc;

/// noxVersion(), in the view table.
const NOX_VERSION: u16 = 5;

/// Whether NOX on the chain runs its pinned final implementation:
/// noxVersion(), the proxy slot and the code at the pinned implementation in
/// one batch. A pin that names no proxy, a revert, or an answer of any other
/// shape is a no; a host that could not be asked is the error.
pub fn nox_final(rpc: &mut Rpc, chain_id: u64) -> Result<bool, i32> {
    let pin = deployed(chain_id, Contract::NoxToken).map_err(|_| ENOENT)?;
    let version = view(NOX_VERSION).and_then(|v| view_calldata(v, &[])).ok_or(EINVAL)?;
    let Some(body) = final_reads(&pin, &version) else {
        return Ok(false);
    };
    let resp = rpc.call(chain_id, &body)?;
    Ok(final_answered(&pin, &resp, keccak))
}
