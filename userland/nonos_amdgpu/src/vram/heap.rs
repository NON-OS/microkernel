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

use super::clear::Clear;
use super::error::VramError;
use super::owner::{Allocation, Owner};

/// The GPU page, AMDGPU_GPU_PAGE_SIZE in Linux amdgpu (amdgpu_gart.h):
/// the unit of every offset and size the allocator deals in.
pub const PAGE: u64 = 4096;

/// A VRAM range and up to `N` allocations in it, kept sorted by offset.
#[derive(Clone, Debug)]
pub struct Vram<const N: usize> {
    pub(super) base: u64,
    pub(super) size: u64,
    pub(super) live: [Allocation; N],
    pub(super) len: usize,
    pub(super) next_id: u64,
}

impl<const N: usize> Vram<N> {
    /// Manages `size` bytes from `base`, clearing all of them first: what
    /// firmware or a past boot left there is no to read.
    pub fn new<C: Clear>(base: u64, size: u64, clear: &mut C) -> Result<Self, VramError> {
        if size == 0 {
            return Err(VramError::ZeroSize);
        }
        for value in [base, size] {
            if !value.is_multiple_of(PAGE) {
                return Err(VramError::Misaligned { value });
            }
        }
        base.checked_add(size).ok_or(VramError::RangeOverflow)?;
        clear.clear(base, size).map_err(|_| VramError::ClearFailed { offset: base, size })?;
        Ok(Vram { base, size, live: [Allocation::EMPTY; N], len: 0, next_id: 1 })
    }

    pub fn base(&self) -> u64 {
        self.base
    }

    pub fn size(&self) -> u64 {
        self.size
    }

    /// The live allocations, lowest offset first.
    pub fn live(&self) -> &[Allocation] {
        &self.live[..self.len]
    }

    /// Bytes held, by everyone.
    pub fn used(&self) -> u64 {
        self.live().iter().map(|a| a.size).sum()
    }

    /// Bytes held by `owner`.
    pub fn held_by(&self, owner: Owner) -> u64 {
        self.live().iter().filter(|a| a.owner == owner).map(|a| a.size).sum()
    }
}
