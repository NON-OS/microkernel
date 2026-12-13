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

//! riscv64 page-table entries, Sv39 and Sv48 (RISC-V Privileged
//! Architecture, 12.4 and 12.5): V, R, W, X, U, G, A and D in bits 0 to 7,
//! the physical page number in bits 10 to 53, and N in bit 63.
//!
//! Three things differ from the neutral flags. An entry is a leaf when any
//! of R, W or X is set, and a pointer to the next table when none is, so a
//! block needs no bit of its own. Write without read is reserved, so every
//! leaf is readable. And the hardware may fault on a clear A or D instead of
//! setting it (12.4.1), so every leaf is built with both set: the manager
//! keeps no accessed or dirty state of its own in an entry.
//!
//! Memory types are left to the attributes of the platform (PMAs). Svpbmt bits
//! 61 and 62 are reserved where the extension is absent and fault there, so
//! DEVICE and NO_CACHE are not written into an entry.

use super::flags;

const V: u64 = 1 << 0;
const R: u64 = 1 << 1;
const W: u64 = 1 << 2;
const X: u64 = 1 << 3;
const U: u64 = 1 << 4;
const G: u64 = 1 << 5;
const A: u64 = 1 << 6;
const D: u64 = 1 << 7;
const PPN_SHIFT: u32 = 10;
const PPN_BITS: u32 = 44;

/// The PPN field, bits 53:10. The output address is not a mask of the entry
/// here: read it with `address`.
pub const ADDR_MASK: u64 = ((1 << PPN_BITS) - 1) << PPN_SHIFT;

const fn ppn(pa: u64) -> u64 {
    ((pa >> 12) << PPN_SHIFT) & ADDR_MASK
}

/// A leaf entry mapping `pa` with `flags`; 0, which maps nothing, when
/// `flags` lacks PRESENT.
#[inline]
pub const fn leaf(pa: u64, flags: u64) -> u64 {
    if flags & flags::PRESENT == 0 {
        return 0;
    }
    let mut e = ppn(pa) | V | R | A | D;
    if flags & flags::WRITABLE != 0 {
        e |= W;
    }
    if flags & flags::NO_EXECUTE == 0 {
        e |= X;
    }
    if flags & flags::USER != 0 {
        e |= U;
    }
    if flags & flags::GLOBAL != 0 {
        e |= G;
    }
    e
}

/// An entry pointing at the next table. U, A and D are reserved in such an
/// entry, and RISC-V checks user access only at the leaf, so
/// `user_accessible` has nothing to set.
#[inline]
pub const fn table(pa: u64, _user_accessible: bool) -> u64 {
    ppn(pa) | V
}

#[inline]
pub const fn is_present(entry: u64) -> bool {
    entry & V != 0
}

/// True when the entry is a leaf, which above the last level is a block.
#[inline]
pub const fn is_block(entry: u64) -> bool {
    is_present(entry) && entry & (R | W | X) != 0
}

#[inline]
pub const fn address(entry: u64) -> u64 {
    ((entry & ADDR_MASK) >> PPN_SHIFT) << 12
}

#[inline]
pub const fn is_writable(entry: u64) -> bool {
    is_block(entry) && entry & W != 0
}

#[inline]
pub const fn is_executable(entry: u64) -> bool {
    is_block(entry) && entry & X != 0
}

#[inline]
pub const fn is_user(entry: u64) -> bool {
    is_block(entry) && entry & U != 0
}

/// A table entry never denies user access below it: the leaf decides.
#[inline]
pub const fn table_grants_user(entry: u64) -> bool {
    is_present(entry) && !is_block(entry)
}

/// No memory type: `leaf` writes none (the platform attributes hold it).
#[inline]
pub const fn memory_type(_entry: u64) -> u64 {
    0
}
