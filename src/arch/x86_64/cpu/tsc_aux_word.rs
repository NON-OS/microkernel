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

//! The word a CPU keeps in its own IA32_TSC_AUX: its dense index plus one.
//! Firmware, a reset or a cleared register leave 0 there, and 0 names no
//! CPU, so a register this kernel has not written never answers for one.

/// The word for the CPU at `index`, or None when no word can hold it.
#[inline]
pub const fn encode(index: u32) -> Option<u32> {
    index.checked_add(1)
}

/// The index `word` names, when it is below `limit`. None for 0 and for
/// any word past the table, which no CPU of this kernel wrote.
#[inline]
pub const fn decode(word: u32, limit: usize) -> Option<usize> {
    if word == 0 {
        return None;
    }
    let index = (word - 1) as usize;
    if index < limit {
        Some(index)
    } else {
        None
    }
}
