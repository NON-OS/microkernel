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

//! D11 as reads and a comparison: the NOX pin of the chain names a proxy, and
//! noxVersion(), the implementation slot of that proxy and the code at the
//! pinned implementation, all read in one batch, are the pinned ones. No
//! capsule state, so the host proofs mount it as it is.

use alloc::vec::Vec;

use nonos_eth_rpc::{hex_bytes, object_for_id, request_batch, request_code};
use nonos_eth_rpc::{request_eth_call, request_storage, string_field};
use nonos_nox_config::{nox_version_matches, pin_matches, Pin, PinnedCode};

pub const ID_VERSION: u64 = 1;
pub const ID_SLOT: u64 = 2;
pub const ID_CODE: u64 = 3;

/// The one batch D11 reads, with `version` the noxVersion() calldata; None
/// when `pin` names no proxy, which no final token is without.
pub fn final_reads(pin: &Pin, version: &[u8]) -> Option<Vec<u8>> {
    let slot = pin.slot()?;
    let named = request_eth_call(&pin.address, version, ID_VERSION);
    let word = request_storage(&pin.address, &slot, ID_SLOT);
    let code = request_code(&pin.code_at(), ID_CODE);
    Some(request_batch(&[&named, &word, &code]))
}

fn result(resp: &[u8], id: u64) -> Option<Vec<u8>> {
    hex_bytes(string_field(object_for_id(resp, id)?, b"result")?)
}

/// Whether `resp`, the answer to final_reads, shows the pinned final token.
/// A revert, a missing answer or an answer of any other shape is a no.
pub fn final_answered(pin: &Pin, resp: &[u8], keccak: impl FnOnce(&[u8]) -> [u8; 32]) -> bool {
    if pin.slot().is_none() {
        return false;
    }
    let (Some(named), Some(word), Some(mut code)) =
        (result(resp, ID_VERSION), result(resp, ID_SLOT), result(resp, ID_CODE))
    else {
        return false;
    };
    nox_version_matches(&named) && pin_matches(pin, Some(&word), &mut code, keccak)
}

/// The read a runtime pin needs, the code at its address; None for a pin
/// that names no runtime (a proxy goes through final_reads; Unread needs
/// none).
pub fn code_read(pin: &Pin) -> Option<Vec<u8>> {
    match pin.code {
        PinnedCode::Runtime(_) => Some(request_code(&pin.address, ID_CODE)),
        _ => None,
    }
}

/// Whether `resp`, the answer to code_read, is the pinned runtime. A pin
/// with no runtime passes here: a proxy is held by final_answered, and an
/// Unread pin (Sepolia, no source in the tree) is not checked.
pub fn code_answered(pin: &Pin, resp: &[u8], keccak: impl FnOnce(&[u8]) -> [u8; 32]) -> bool {
    if !matches!(pin.code, PinnedCode::Runtime(_)) {
        return true;
    }
    let Some(mut code) = result(resp, ID_CODE) else { return false };
    pin_matches(pin, None, &mut code, keccak)
}
