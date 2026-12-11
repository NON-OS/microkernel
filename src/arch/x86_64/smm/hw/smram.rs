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

//! `read_smram`: copies physical memory at an SMRAM address through the
//! directmap a volatile byte at a time; `None` outside the directmap.

use alloc::vec::Vec;

/// `size` bytes of physical memory at `base`, read through the directmap a
/// volatile byte at a time; None when any of it lies outside the directmap.
/// SMRAM is named by physical address (the legacy window, TSEG). Read as a
/// virtual address, as before, it reached SMRAM only through the loader
/// identity map, which is gone once memory init ends. Outside SMM the
/// chipset answers a read of SMRAM with bus data rather than a fault.
pub fn read_smram(base: u64, size: usize) -> Option<Vec<u8>> {
    use crate::memory::layout::{DIRECTMAP_BASE, DIRECTMAP_SIZE};
    let end = base.checked_add(size as u64)?;
    if end > DIRECTMAP_SIZE {
        return None;
    }
    let mut data = alloc::vec![0u8; size];
    for (i, b) in data.iter_mut().enumerate() {
        // SAFETY: base + i < end <= DIRECTMAP_SIZE, so the address lies in
        // the directmap, which maps all physical memory readable.
        *b = unsafe { core::ptr::read_volatile((DIRECTMAP_BASE + base + i as u64) as *const u8) };
    }
    Some(data)
}
