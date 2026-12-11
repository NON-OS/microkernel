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

//! What the register can and cannot answer: every index a CPU writes reads
//! back as itself, and a word no CPU of this kernel wrote names no CPU.

use super::word::{decode, encode};

const LIMIT: usize = 64;

#[test]
fn every_index_a_cpu_writes_reads_back_as_itself() {
    for index in 0..LIMIT as u32 {
        let word = encode(index).expect("an index below the table has a word");
        assert_eq!(decode(word, LIMIT), Some(index as usize));
    }
}

#[test]
fn a_cleared_or_never_written_register_names_no_cpu() {
    assert_eq!(decode(0, LIMIT), None);
}

#[test]
fn a_word_past_the_table_names_no_cpu() {
    assert_eq!(decode(LIMIT as u32 + 1, LIMIT), None);
    assert_eq!(decode(u32::MAX, LIMIT), None);
    assert_eq!(encode(u32::MAX), None);
}

#[test]
fn no_index_is_written_as_the_cleared_word() {
    for index in [0, 1, LIMIT as u32 - 1, u32::MAX - 1] {
        assert_ne!(encode(index), Some(0));
    }
}
