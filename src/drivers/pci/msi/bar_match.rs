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

//! Whether a BAR still decodes where the caller thinks, from the register
//! values alone, apart from config space so a host test can run it.

/// Memory Space Enable in the Command register.
const MEMORY_SPACE: u16 = 1 << 1;
/// A memory BAR type bits 2:1; 0b10 is a 64-bit BAR whose upper half is
/// the next register.
const TYPE_BITS: u32 = 0b110;
const TYPE_64: u32 = 0b100;
const ADDR_MASK: u32 = 0xFFFF_FFF0;

/// Whether a function with Command `command` and BAR registers `lo` (and
/// `hi`, the next register) decodes memory at `base`: memory decode on,
/// a memory BAR, and its address, both halves for a 64-bit one, `base`.
pub(crate) const fn decodes_at(command: u16, lo: u32, hi: u32, base: u64) -> bool {
    if command & MEMORY_SPACE == 0 || lo & 1 != 0 {
        return false;
    }
    let low = (lo & ADDR_MASK) as u64;
    let live = if lo & TYPE_BITS == TYPE_64 { low | (hi as u64) << 32 } else { low };
    live == base
}
