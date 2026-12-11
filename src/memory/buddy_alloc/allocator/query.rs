// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! `VmapAllocator` queries: whether an address starts an allocation and
//! the size it was given.

use super::core::VmapAllocator;

impl VmapAllocator {
    pub fn is_allocated(&self, addr: u64) -> bool {
        self.allocated_blocks.contains_key(&addr)
    }
    pub fn get_size(&self, addr: u64) -> Option<usize> {
        self.allocated_blocks.get(&addr).map(|b| b.size)
    }
}
