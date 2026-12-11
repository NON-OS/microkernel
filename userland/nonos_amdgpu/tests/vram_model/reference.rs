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

use nonos_amdgpu::vram::{Owner, VramError, PAGE};

/// The rules of the allocator restated over a page map: each page free or held
/// as (owner, id); first fit is the lowest aligned page that starts a run
/// of free pages long enough.
#[derive(Clone)]
pub struct Reference {
    pub base: u64,
    pub pages: Vec<Option<(Owner, u64)>>,
    pub slots: usize,
    pub next_id: u64,
}

impl Reference {
    pub fn new(base: u64, pages: usize, slots: usize) -> Reference {
        Reference { base, pages: vec![None; pages], slots, next_id: 1 }
    }

    fn held(&self) -> usize {
        let mut ids: Vec<u64> = self.pages.iter().flatten().map(|p| p.1).collect();
        ids.sort_unstable();
        ids.dedup();
        ids.len()
    }

    /// The offset and id a request gets, or its refusal.
    pub fn alloc(&mut self, owner: Owner, size: u64, align: u64) -> Result<(u64, u64), VramError> {
        if size == 0 {
            return Err(VramError::ZeroSize);
        }
        if !size.is_multiple_of(PAGE) {
            return Err(VramError::Misaligned { value: size });
        }
        if !align.is_power_of_two() {
            return Err(VramError::BadAlignment { align });
        }
        if self.held() == self.slots {
            return Err(VramError::TableFull);
        }
        let n = (size / PAGE) as usize;
        let start = (0..self.pages.len()).find(|&p| {
            (self.base + p as u64 * PAGE).is_multiple_of(align.max(PAGE))
                && p + n <= self.pages.len()
                && self.pages[p..p + n].iter().all(Option::is_none)
        });
        let Some(p) = start else { return Err(VramError::OutOfMemory { size }) };
        let id = self.next_id;
        self.next_id += 1;
        self.pages[p..p + n].fill(Some((owner, id)));
        Ok((self.base + p as u64 * PAGE, id))
    }

    /// The refusal a free gets, if any, and the pages it would clear.
    pub fn check_free(&self, owner: Owner, id: u64) -> Result<Vec<usize>, VramError> {
        let pages: Vec<usize> = (0..self.pages.len()).filter(|&p| matches!(self.pages[p], Some((_, i)) if i == id)).collect();
        let Some(&first) = pages.first() else {
            return Err(if id != 0 && id < self.next_id { VramError::DoubleFree { id } } else { VramError::UnknownHandle { id } });
        };
        let holder = self.pages[first].map(|p| p.0).unwrap_or(owner);
        if holder != owner {
            return Err(VramError::WrongOwner { owner, holder });
        }
        Ok(pages)
    }

    pub fn commit_free(&mut self, pages: &[usize]) {
        for &p in pages {
            self.pages[p] = None;
        }
    }
}
