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

//! Letting go of VRAM: the region is zeroed before it rejoins the free
//! space, so the next owner, whoever it is, reads zeros.

use super::clear::Clear;
use super::error::VramError;
use super::heap::Vram;
use super::owner::Owner;

impl<const N: usize> Vram<N> {
    /// Frees allocation `id`, which `owner` must hold.
    pub fn free<C: Clear>(&mut self, owner: Owner, id: u64, clear: &mut C) -> Result<(), VramError> {
        let Some(slot) = self.live().iter().position(|a| a.id == id) else {
            return Err(if id != 0 && id < self.next_id {
                VramError::DoubleFree { id }
            } else {
                VramError::UnknownHandle { id }
            });
        };
        let a = self.live[slot];
        if a.owner != owner {
            return Err(VramError::WrongOwner { owner, holder: a.owner });
        }
        clear
            .clear(a.offset, a.size)
            .map_err(|_| VramError::ClearFailed { offset: a.offset, size: a.size })?;
        self.live.copy_within(slot + 1..self.len, slot);
        self.len -= 1;
        Ok(())
    }

    /// Frees everything `owner` holds, as when its grant is revoked. Stops
    /// at the first region that will not clear, which stays held.
    pub fn release<C: Clear>(&mut self, owner: Owner, clear: &mut C) -> Result<usize, VramError> {
        let mut freed = 0;
        while let Some(a) = self.live().iter().find(|a| a.owner == owner).copied() {
            self.free(owner, a.id, clear)?;
            freed += 1;
        }
        Ok(freed)
    }
}
