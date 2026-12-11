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

//! `BuddyBlock`, a free block by address and order, and `AllocatedBlock`,
//! a handed-out block with its size, order and flags.

#[derive(Debug, Clone, Copy)]
pub struct BuddyBlock {
    pub addr: u64,
    pub order: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct AllocatedBlock {
    pub addr: u64,
    pub size: usize,
    pub order: usize,
    pub flags: u32,
}
