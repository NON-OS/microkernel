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

//! Read-modify-write of one baseband register: a field set to a value, or
//! bits set or cleared.

use crate::regs::Mmio;

// Read-modify-write the bits under `msk` to `val`, aligned to the mask's low bit.
pub(super) fn mask<M: Mmio>(mmio: &M, off: usize, msk: u32, val: u32) {
    let shift = msk.trailing_zeros();
    let cur = mmio.read32(off);
    mmio.write32(off, (cur & !msk) | ((val << shift) & msk));
}

pub(super) fn set<M: Mmio>(mmio: &M, off: usize, bits: u32) {
    let cur = mmio.read32(off);
    mmio.write32(off, cur | bits);
}

pub(super) fn clr<M: Mmio>(mmio: &M, off: usize, bits: u32) {
    let cur = mmio.read32(off);
    mmio.write32(off, cur & !bits);
}
