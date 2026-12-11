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

//! NoxMachineBond logs the licence of a city to trade is drawn from: a machine
//! registered with its bond, the bond changing, an exit requested and a
//! slash (abi/NOX_WORK_V1.md section 6).

use super::topics::*;
use super::{addr, bytes32, u64_of, u8_of, uint, word, words, Record};

pub(super) fn read(topics: &[[u8; 32]], data: &[u8]) -> Option<Record> {
    let w = |i| word(data, i);
    let words = |n: usize| words(data, n);
    match topics {
        [t, machine_id, operator, owner] if *t == REGISTERED_TOPIC && words(2) => {
            Some(Record::Registered {
                machine_id: *machine_id,
                operator: addr(operator)?,
                owner: addr(owner)?,
                release: bytes32(w(0)?)?,
                amount: uint(w(1)?, 16)?,
            })
        }
        [t, machine_id, reason, prover] if *t == SLASHED_TOPIC && words(1) => {
            Some(Record::Slashed {
                machine_id: *machine_id,
                reason: u8_of(reason)?,
                prover: addr(prover)?,
                amount: uint(w(0)?, 16)?,
            })
        }
        [t, machine_id] if *t == EXIT_REQUESTED_TOPIC && words(1) => {
            Some(Record::ExitRequested { machine_id: *machine_id, withdrawable_at: u64_of(w(0)?)? })
        }
        [t, machine_id] if *t == BOND_CHANGED_TOPIC && words(2) => Some(Record::BondChanged {
            machine_id: *machine_id,
            bond: uint(w(0)?, 16)?,
            locked: uint(w(1)?, 16)?,
        }),
        _ => None,
    }
}
