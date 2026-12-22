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

//! A memory range the SRAT places in a proximity domain.

#[derive(Debug, Clone, Copy)]
pub struct NumaMemoryRegion {
    pub base: u64,
    pub length: u64,
    pub proximity_domain: u32,
    pub hot_pluggable: bool,
    pub non_volatile: bool,
}

impl NumaMemoryRegion {
    pub fn end(&self) -> u64 {
        self.base.saturating_add(self.length)
    }

    /* Offset from base, not a comparison with end(), which saturates and
    would leave out the last byte of the address space. */
    pub fn contains(&self, addr: u64) -> bool {
        addr >= self.base && addr - self.base < self.length
    }
}
