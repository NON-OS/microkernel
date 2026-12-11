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

//! D11: the NOX of the chain runs its final implementation, NONOS_NOX_FINAL, with
//! no blacklist, pause or upgrade left. noxVersion() must name it, and the
//! code at the implementation the ERC-1967 slot names of the proxy must be the
//! pinned runtime (nonos_nox_config final_token).

use alloc::vec::Vec;

use nonos_eth_rpc::{hex_bytes, object_for_id, request_batch, request_eth_call, string_field};
use nonos_eth_rpc::{request_code, request_storage};
use nonos_nox_config::IMPLEMENTATION_SLOT;
use nonos_nox_config::{address, nox_final_code_matches, nox_version_matches, Contract};
use nonos_settle_proto::{view, view_calldata, EINVAL, ENOENT};

use crate::keccak::keccak;
use crate::net::Rpc;

/// noxVersion(), in the view table.
const NOX_VERSION: u16 = 5;

/// Whether the NOX of the chain runs its final implementation. noxVersion() and
/// the implementation slot are read in one batch, then the code at that
/// implementation. A revert, or an answer of any other shape, is a no; a
/// host that could not be asked is the error.
pub fn nox_final(rpc: &mut Rpc, chain_id: u64) -> Result<bool, i32> {
    let nox = address(chain_id, Contract::NoxToken).map_err(|_| ENOENT)?;
    let version = view(NOX_VERSION).and_then(|v| view_calldata(v, &[])).ok_or(EINVAL)?;
    let named = request_eth_call(&nox, &version, 1);
    let slot = request_storage(&nox, &IMPLEMENTATION_SLOT, 2);
    let resp = rpc.call(chain_id, &request_batch(&[&named, &slot]))?;
    let (Some(named), Some(slot)) = (result(&resp, 1), result(&resp, 2)) else {
        return Ok(false);
    };
    if !nox_version_matches(&named) {
        return Ok(false);
    }
    let Some(implementation) = slot_address(&slot) else {
        return Ok(false);
    };
    let resp = rpc.call(chain_id, &request_code(&implementation, 1))?;
    let Some(mut code) = result(&resp, 1) else {
        return Ok(false);
    };
    Ok(nox_final_code_matches(&mut code, &implementation, keccak))
}

/* The bytes of answer `id` result, when it has one. */
fn result(resp: &[u8], id: u64) -> Option<Vec<u8>> {
    hex_bytes(string_field(object_for_id(resp, id)?, b"result")?)
}

/* The address a storage word holds: 32 bytes, the top 12 zero. */
fn slot_address(word: &[u8]) -> Option<[u8; 20]> {
    let (pad, at) = word.split_at_checked(12)?;
    if pad.iter().any(|b| *b != 0) {
        return None;
    }
    at.try_into().ok()
}
