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

//! Frame allocator stats: `get_stats` gives allocated frames and regions,
//! and `total_free_frames` reads the `phys` bitmap.

use super::global::get_allocator;
use crate::memory::phys;

pub fn get_stats() -> (usize, usize) {
    let allocator = get_allocator().lock();
    (allocator.total_allocated(), allocator.regions_available())
}

pub fn total_free_frames() -> usize {
    phys::total_free_frames()
}
