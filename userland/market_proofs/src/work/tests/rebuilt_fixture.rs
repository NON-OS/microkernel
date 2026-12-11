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
//! The registry as the tests of rebuilt.rs answer it: `reproduced` by
//! anchor, and the claim of each anchor in a state, laid out as claimOf
//! returns a Claim.

use alloc::vec::Vec;

use sha3::{Digest, Keccak256};

use super::words::{word, CHAIN};
use crate::bonds::Ask;
use crate::work::{WorkCache, VIEW_CLAIM, VIEW_REBUILT};

pub const DIGEST: [u8; 32] = [0xd1; 32];
pub const A: [u8; 32] = [0xa1; 32];
pub const B: [u8; 32] = [0xb2; 32];
pub const OPEN: u8 = 1;
pub const UPHELD: u8 = 4;

pub fn claim_id(anchor: [u8; 32]) -> [u8; 32] {
    Keccak256::digest([anchor, DIGEST].concat()).into()
}

pub fn ask_reproduced(anchor: [u8; 32]) -> Option<Ask> {
    Some(Ask { chain: CHAIN, view: VIEW_REBUILT, args: Vec::from([anchor, DIGEST]) })
}

pub fn ask_claim(anchor: [u8; 32]) -> Option<Ask> {
    Some(Ask { chain: CHAIN, view: VIEW_CLAIM, args: Vec::from([claim_id(anchor)]) })
}

/// claimOf of a claim of `anchor` and DIGEST in `state`, nine words and
/// an empty list of attesters.
pub fn claim(anchor: [u8; 32], state: u8) -> Vec<[u8; 32]> {
    let mut w = Vec::from([word(32), anchor, DIGEST, word(state.into())]);
    w.extend([[0; 32]; 4]);
    w.extend([word(0x120), word(0), word(0)]);
    w
}

/// Answers every read queued: `reproduced` of an anchor, and the state of
/// its claim, by anchor.
pub fn serve(c: &mut WorkCache, reproduced: &[[u8; 32]], states: &[([u8; 32], u8)], ms: u64) {
    let mut ask = c.next(ms);
    while let Some(a) = ask {
        let words = match a.view == VIEW_REBUILT {
            true => Vec::from([word(reproduced.contains(&a.args[0]) as u128)]),
            false => {
                let hit = states.iter().find(|(anchor, _)| claim_id(*anchor) == a.args[0]);
                hit.map_or(claim([0; 32], 0), |(anchor, state)| claim(*anchor, *state))
            }
        };
        ask = c.on_answer(Some(words), ms);
    }
}
