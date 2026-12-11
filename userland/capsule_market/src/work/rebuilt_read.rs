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
//! The registry reads of rebuilt.rs as settle asks them and as their words
//! are kept: `reproduced(anchor, digest)`, view 90, one ABI bool; and
//! `claimOf(keccak256(anchor | digest))`, view 91, a Claim whose state is
//! its fourth word, REFUTED (3) once a jury found the digest does not
//! rebuild. A claim that names another pair, or words of another shape,
//! are dropped. Pure.

use alloc::vec::Vec;

use sha3::{Digest, Keccak256};

use super::cache::WorkCache;
use super::rebuilt::RebuiltKey;

pub const VIEW_REBUILT: u16 = 90;
pub const VIEW_CLAIM: u16 = 91;
/// The state of a claim a jury refuted (registry_state.vy).
pub const REFUTED: u8 = 3;

/// The word of a small number, or None when it is not one.
fn small(word: &[u8; 32]) -> Option<u8> {
    let (high, last) = word.split_at(31);
    match (high.iter().all(|b| *b == 0), last) {
        (true, [n]) => Some(*n),
        _ => None,
    }
}

impl RebuiltKey {
    /// The view and its arguments.
    pub fn ask(&self) -> (u16, Vec<[u8; 32]>) {
        if !self.claim {
            return (VIEW_REBUILT, Vec::from([self.anchor, self.digest]));
        }
        let mut pair = [0u8; 64];
        pair[..32].copy_from_slice(&self.anchor);
        pair[32..].copy_from_slice(&self.digest);
        (VIEW_CLAIM, Vec::from([Keccak256::digest(pair).into()]))
    }
}

impl WorkCache {
    /// Keep the answer to `key` if it is of the shape its view returns.
    pub(super) fn put_rebuilt(&mut self, key: RebuiltKey, words: &[[u8; 32]], now: u64) {
        let yes = match (key.claim, words) {
            (false, [word]) => match small(word) {
                Some(b @ (0 | 1)) => b == 1,
                _ => return,
            },
            (true, [offset, anchor, digest, state, ..]) => {
                let Some(state) = small(state) else { return };
                if small(offset) != Some(32) {
                    return;
                }
                let names = *anchor == key.anchor && *digest == key.digest;
                names && state == REFUTED
            }
            _ => return,
        };
        self.keep_rebuilt(key, yes, now);
    }
}
