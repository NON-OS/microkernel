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

/// Whoever holds VRAM: the grant of an agent, as the capsule numbers them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Owner(pub u32);

/// One held region. `id` is unique for the life of the allocator, so a stale
/// handle is told apart from a live one at the same offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Allocation {
    pub id: u64,
    pub offset: u64,
    pub size: u64,
    pub owner: Owner,
}

impl Allocation {
    pub(super) const EMPTY: Allocation = Allocation { id: 0, offset: 0, size: 0, owner: Owner(0) };

    /// One past the last byte of the region. Never overflows: the allocator
    /// only places regions inside a range whose end fits 64 bits.
    pub const fn end(&self) -> u64 {
        self.offset + self.size
    }
}
