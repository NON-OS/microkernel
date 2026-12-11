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

//! NoxJury logs the jury hall is drawn from: a panel opened for a
//! subject, the five machines drawn, the verdict, a failure and the final
//! word after the appeal window (abi/NOX_WORK_V1.md section 9).

use super::topics::*;
use super::{bytes32, flag, u64_of, u8_of, uint, word, words, Record};

pub(super) fn read(topics: &[[u8; 32]], data: &[u8]) -> Option<Record> {
    let w = |i| word(data, i);
    let words = |n: usize| words(data, n);
    match topics {
        [t, jury_id, subject_id] if *t == JURY_OPENED_TOPIC && words(2) => {
            Some(Record::JuryOpened {
                jury_id: *jury_id,
                subject_kind: u8_of(w(0)?)?,
                subject_id: *subject_id,
                draw_block: u64_of(w(1)?)?,
            })
        }
        [t, jury_id] if *t == JURY_DRAWN_TOPIC && words(5) => {
            let mut jurors = [[0u8; 32]; 5];
            for (i, j) in jurors.iter_mut().enumerate() {
                *j = bytes32(w(i)?)?;
            }
            Some(Record::JuryDrawn { jury_id: *jury_id, jurors })
        }
        [t, jury_id] if *t == VERDICT_TOPIC && words(2) => Some(Record::Verdict {
            jury_id: *jury_id,
            outcome: uint(w(0)?, 16)?,
            majority: u8_of(w(1)?)?,
        }),
        [t, jury_id] if *t == JURY_FAILED_TOPIC && words(0) => {
            Some(Record::JuryFailed { jury_id: *jury_id })
        }
        [t, jury_id] if *t == VERDICT_FINAL_TOPIC && words(2) => Some(Record::VerdictFinal {
            jury_id: *jury_id,
            outcome: uint(w(0)?, 16)?,
            reversed: flag(w(1)?)?,
        }),
        _ => None,
    }
}
