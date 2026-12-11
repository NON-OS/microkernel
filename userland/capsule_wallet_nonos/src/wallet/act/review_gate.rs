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

//! The code gate of a review: a transaction to a configured contract is
//! reviewed only when the chain holds the code its pin names. The reads go
//! into the review batch; the draft, and so any send, is made only through
//! `gated`, which makes nothing when the answers are not the pinned code.

use alloc::vec::Vec;

use nonos_eth_rpc::request_eth_call;
use nonos_eth_rpc::{hex_bytes, object_for_id, request_code, request_storage, string_field};
use nonos_nox_config::{nox_version_matches, pin_matches, pinned_at};
use nonos_settle_proto::{view, view_calldata};

/// The batch ids of the implementation slot and the code.
pub const ID_SLOT: u64 = 8;
pub const ID_CODE: u64 = 9;
/// Batch id for the version returned by the NOX token proxy.
pub const ID_VERSION: u64 = 10;
/// View table entry for the final token version.
const NOX_VERSION: u16 = 5;

/// Said when the answers are not the pinned code.
pub const UNRECOGNISED: &str = "Token contract not recognised, nothing sent.";

/// The reads to add to the review batch of a transaction to `to` on
/// `chain_id`: none when no pinned contract is there.
pub fn gate_reads(chain_id: u64, to: &[u8; 20]) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    let Some(pin) = pinned_at(chain_id, to) else { return out };
    if !pin.read() {
        return out;
    }
    if let Some(slot) = pin.slot() {
        out.push(request_storage(&pin.address, &slot, ID_SLOT));
    }
    out.push(request_code(&pin.code_at(), ID_CODE));
    if pin.slot().is_some() {
        let Some(data) = view(NOX_VERSION).and_then(|v| view_calldata(v, &[])) else {
            return Vec::new();
        };
        out.push(request_eth_call(&pin.address, &data, ID_VERSION));
    }
    out
}

fn answer(resp: &[u8], id: u64) -> Option<Vec<u8>> {
    hex_bytes(string_field(object_for_id(resp, id)?, b"result")?)
}

/// Whether `resp`, the review batch answer, shows the pinned code at `to`.
/// A contract with no pin passes; a missing or unreadable answer does not.
pub fn gate_passes(
    chain_id: u64,
    to: &[u8; 20],
    resp: &[u8],
    keccak: impl FnOnce(&[u8]) -> [u8; 32],
) -> bool {
    let Some(pin) = pinned_at(chain_id, to) else { return true };
    if !pin.read() {
        return false;
    }
    let slot = match pin.slot() {
        Some(_) => match answer(resp, ID_SLOT) {
            Some(s) if answer(resp, ID_VERSION).is_some_and(|v| nox_version_matches(&v)) => Some(s),
            _ => return false,
        },
        None => None,
    };
    let Some(mut code) = answer(resp, ID_CODE) else { return false };
    pin_matches(&pin, slot.as_deref(), &mut code, keccak)
}

/// `then`, the step that makes the draft, run only when the gate passes;
/// UNRECOGNISED, with `then` never run, when it does not.
pub fn gated<T>(
    chain_id: u64,
    to: &[u8; 20],
    resp: &[u8],
    keccak: impl FnOnce(&[u8]) -> [u8; 32],
    then: impl FnOnce() -> Result<T, &'static str>,
) -> Result<T, &'static str> {
    if gate_passes(chain_id, to, resp, keccak) {
        then()
    } else {
        Err(UNRECOGNISED)
    }
}
