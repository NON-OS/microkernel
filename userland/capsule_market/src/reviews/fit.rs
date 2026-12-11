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

//! How many reviews one answer holds: the newest, while they fit.

use alloc::vec::Vec;

/// The first records of `records`, newest first, that fit in `room` bytes
/// of a reviews answer, its count and lengths counted.
pub fn fitted<'a>(records: &[&'a [u8]], room: usize) -> Vec<&'a [u8]> {
    let mut used = 2usize;
    let fits = |r: &&&[u8]| {
        used = used.saturating_add(2).saturating_add(r.len());
        used <= room
    };
    records.iter().take_while(fits).copied().collect()
}
