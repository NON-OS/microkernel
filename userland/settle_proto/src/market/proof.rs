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

//! NoxProofBounty logs the proof rewards of the bounty board are drawn from:
//! a bounty posted with its statement and reward, won by the proof of a machine,
//! or unmet (abi/NOX_WORK_V1_2.md).

use super::topics_bond::*;
use super::{addr, bytes32, u64_of, u8_of, uint, word, words, Record};

pub(super) fn read(topics: &[[u8; 32]], data: &[u8]) -> Option<Record> {
    let w = |i| word(data, i);
    let words = |n: usize| words(data, n);
    match topics {
        [t, bounty_id, poster] if *t == PROOF_POSTED_TOPIC && words(4) => {
            Some(Record::ProofPosted {
                bounty_id: *bounty_id,
                poster: addr(poster)?,
                statement: bytes32(w(0)?)?,
                reward: uint(w(1)?, 16)?,
                commit_end: u64_of(w(2)?)?,
                reveal_end: u64_of(w(3)?)?,
            })
        }
        [t, bounty_id, machine_id] if *t == PROOF_WON_TOPIC && words(1) => Some(Record::ProofWon {
            bounty_id: *bounty_id,
            machine_id: *machine_id,
            proof_hash: bytes32(w(0)?)?,
        }),
        [t, bounty_id] if *t == PROOF_UNMET_TOPIC && words(1) => {
            Some(Record::ProofUnmet { bounty_id: *bounty_id, reason: u8_of(w(0)?)? })
        }
        _ => None,
    }
}
