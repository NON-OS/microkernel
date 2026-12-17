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

//! `reproduced(anchorId, digest)` of NoxReleaseRegistry, recomputed from
//! storage proven at the anchored block the way the contract computes it:
//! a jury upheld the claim; or it counted when it was challenged; or it is
//! open with QUORUM attesters and its window ended by the block time. A
//! word no claim the contract writes could hold is refused, never read as
//! no. No network here, so the host proofs mount this file as it is.

use alloc::vec::Vec;

use nonos_eth_proof::{keccak, slot_after, vyper_slot};
use nonos_nox_config::{CLAIMS_SLOT, CLAIM_ATTESTERS, CLAIM_COUNTED, CLAIM_STATE};
use nonos_nox_config::{CLAIM_CHALLENGED, CLAIM_OPEN, CLAIM_UPHELD};
use nonos_nox_config::{MAX_ATTESTERS, QUORUM, WINDOW_END_SLOT};
use nonos_settle_proto::EPROTO;

/// keccak256(abi_encode(anchorId, digest)): the id the claim is filed under.
pub fn claim_id(anchor: &[u8; 32], digest: &[u8; 32]) -> [u8; 32] {
    keccak(&[*anchor, *digest].concat())
}

/// The state, attester count and counted flag of the claim, then its
/// window end: the four slots `reproduced` reads.
pub fn claim_slots(claim: &[u8; 32]) -> Vec<[u8; 32]> {
    let base = vyper_slot(CLAIMS_SLOT, claim);
    let mut slots: Vec<[u8; 32]> = [CLAIM_STATE, CLAIM_ATTESTERS, CLAIM_COUNTED]
        .iter()
        .map(|&m| slot_after(&base, m))
        .collect();
    slots.push(vyper_slot(WINDOW_END_SLOT, claim));
    slots
}

/// The answer to `reproduced`, one ABI bool word, from the words of the
/// slots `claim_slots` names, at a block of time `timestamp`.
pub fn reproduced(words: &[[u8; 32]], timestamp: u64) -> Result<[u8; 32], i32> {
    let [state, attesters, counted, window_end] = words else { return Err(EPROTO) };
    let state = u8::try_from(small(state, u64::from(u8::MAX))?).map_err(|_| EPROTO)?;
    let attesters = small(attesters, MAX_ATTESTERS)?;
    let counted = small(counted, 1)? == 1;
    let window_end = small(window_end, u64::MAX)?;
    let yes = match state {
        CLAIM_UPHELD => true,
        CLAIM_CHALLENGED => counted,
        CLAIM_OPEN => attesters >= QUORUM && timestamp >= window_end,
        _ => false,
    };
    let mut word = [0u8; 32];
    if let Some(last) = word.last_mut() {
        *last = u8::from(yes);
    }
    Ok(word)
}

/// A storage word that holds an integer no larger than `max`.
fn small(word: &[u8; 32], max: u64) -> Result<u64, i32> {
    let (high, low) = word.split_at(24);
    let low: [u8; 8] = low.try_into().map_err(|_| EPROTO)?;
    let n = u64::from_be_bytes(low);
    match high.iter().all(|&b| b == 0) && n <= max {
        true => Ok(n),
        false => Err(EPROTO),
    }
}
