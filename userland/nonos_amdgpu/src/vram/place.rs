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

//! First fit: the lowest offset, at the asked alignment, where the region
//! fits between its neighbours.

use super::error::VramError;
use super::heap::{Vram, PAGE};
use super::owner::{Allocation, Owner};

fn align_up(at: u64, align: u64) -> Option<u64> {
    at.checked_add(align - 1).map(|x| x & !(align - 1))
}

impl<const N: usize> Vram<N> {
    /// `size` bytes for `owner` at an `align`-byte boundary (a page at
    /// least). The bytes read zero.
    pub fn alloc(&mut self, owner: Owner, size: u64, align: u64) -> Result<Allocation, VramError> {
        if size == 0 {
            return Err(VramError::ZeroSize);
        }
        if !size.is_multiple_of(PAGE) {
            return Err(VramError::Misaligned { value: size });
        }
        if !align.is_power_of_two() {
            return Err(VramError::BadAlignment { align });
        }
        if self.len == N {
            return Err(VramError::TableFull);
        }
        let align = align.max(PAGE);
        let end = self.base + self.size;
        let mut cursor = self.base;
        for slot in 0..=self.len {
            let gap_end = if slot < self.len { self.live[slot].offset } else { end };
            let fits = align_up(cursor, align)
                .and_then(|start| start.checked_add(size).map(|stop| (start, stop)))
                .filter(|(_, stop)| *stop <= gap_end);
            if let Some((offset, _)) = fits {
                return Ok(self.insert(slot, owner, offset, size));
            }
            if slot < self.len {
                cursor = self.live[slot].end();
            }
        }
        Err(VramError::OutOfMemory { size })
    }

    fn insert(&mut self, slot: usize, owner: Owner, offset: u64, size: u64) -> Allocation {
        let a = Allocation { id: self.next_id, offset, size, owner };
        self.next_id += 1;
        self.live.copy_within(slot..self.len, slot + 1);
        self.live[slot] = a;
        self.len += 1;
        a
    }
}
