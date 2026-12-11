// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

// A 4 KiB page-table frame is a 512-entry u64 array. The
// bootloader writes through the UEFI identity map to populate
// these pages; `phys` is the bus-side address that ends up in CR3
// or in the pointer entry of a parent table.

#[derive(Debug, Clone, Copy)]
pub struct PageTable {
    pub phys: u64,
}

impl PageTable {
    pub fn from_phys(phys: u64) -> Self {
        Self { phys }
    }

    /// # Safety
    /// `phys` is a 4 KiB-aligned page-table frame the loader allocated,
    /// identity mapped and writable (true during UEFI Boot Services and the
    /// loader pre-jump window), and no other reference to it is live.
    pub unsafe fn write_entry(&self, index: usize, value: u64) {
        // SAFETY: the contract of this fn; the index is bounds-checked below.
        let table = unsafe { &mut *(self.phys as *mut [u64; 512]) };
        table[index] = value;
    }

    /// # Safety
    /// As `write_entry`: `phys` is a loader-allocated page-table frame,
    /// identity mapped.
    pub unsafe fn read_entry(&self, index: usize) -> u64 {
        // SAFETY: the contract of this fn; the index is bounds-checked below.
        let table = unsafe { &*(self.phys as *const [u64; 512]) };
        table[index]
    }
}
