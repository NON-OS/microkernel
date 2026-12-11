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

//! The dword a 16-bit config write puts back. Pure, so kernel_proofs checks
//! it by path.
//!
//! The accessor underneath deals in dwords, so a 16-bit write reads the
//! dword, replaces its half and writes the whole of it. The half beside
//! Command is Status, whose error bits are write-one-to-clear: writing back
//! what was read cleared every error latched since reset (NKA-2026-040).
//! Status is written as zero instead; none of its bits changes on a zero.

/// The Command register; Status is the upper half of its dword.
pub(crate) const COMMAND: u8 = 0x04;

/// The dword to write for `value` at `offset`, from `word`, the dword read
/// at `offset & 0xFC`.
pub(crate) const fn merge16(word: u32, offset: u8, value: u16) -> u32 {
    let shift = (offset & 2) * 8;
    let kept = if offset & 0xFC == COMMAND && shift == 0 {
        0
    } else {
        word & !(0xFFFFu32 << shift)
    };
    kept | ((value as u32) << shift)
}
