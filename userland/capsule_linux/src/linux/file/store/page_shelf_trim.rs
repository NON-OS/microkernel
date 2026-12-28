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

//! Which kept pages go once the shelf is past its budget: the files least
//! recently used first, then, when the file in use is past the budget alone,
//! its pages from the first, as a file read to its end leaves them behind.
//! Pure, so the host proofs hold it.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

pub type Pages = BTreeMap<usize, Vec<u8>>;

/// One file on the shelf: its digest, its kept pages, the bytes they count.
pub type Kept = ([u8; 16], Pages, usize);

/// Bring `shelf` within `budget` bytes, each page counted as `page`: the
/// files least recently used, the first ones, go whole; the last, the file in
/// use, keeps only as many of its last pages as the budget holds.
pub fn trim(shelf: &mut Vec<Kept>, budget: usize, page: usize) {
    let mut total: usize = shelf.iter().map(|e| e.2).sum();
    while total > budget && shelf.len() > 1 {
        total -= shelf.remove(0).2;
    }
    let Some(last) = shelf.last_mut() else { return };
    while last.2 > budget {
        if last.1.pop_first().is_none() {
            break;
        }
        last.2 = last.1.len() * page;
    }
}
