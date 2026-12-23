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

//! The kernel's page-table pool (nonos-ro-page-tables): 2 MiB blocks of
//! table frames kept in a book (table_book.rs). A block is carved from a
//! run of 1023 frames, the head and tail given back; when no run is free,
//! or the book holds all it may, no table is given.

use super::table_book::Book;
use super::table_grow::{carve, take_or_grow};
use crate::memory::addr::PhysAddr;
use spin::Mutex;

/// A run that always holds one aligned 2 MiB block.
const RUN: usize = 1023;

static BOOK: Mutex<Book> = Mutex::new(Book::new());

/// A table frame of the pool, or None when it cannot grow (table_book.rs).
pub(super) fn take() -> Option<PhysAddr> {
    let undo = |base: u64| _ = crate::memory::phys::free_contiguous(base, 512);
    take_or_grow(&mut BOOK.lock(), grow, undo).map(PhysAddr::new)
}

/// Whether `pa` was a pool frame in use, now free again.
pub(super) fn give(pa: PhysAddr) -> bool {
    BOOK.lock().give(pa.as_u64())
}

/// A fresh 2 MiB block, its run's head and tail given back.
fn grow() -> Option<u64> {
    let flags = crate::memory::phys::AllocFlags::empty();
    let start = crate::memory::phys::alloc_contiguous(RUN, flags)?;
    let Some((base, head, tail)) = carve(start, RUN as u64) else {
        let _ = crate::memory::phys::free_contiguous(start, RUN);
        return None;
    };
    for (at, frames) in [head, tail] {
        if frames != 0 {
            let _ = crate::memory::phys::free_contiguous(at, frames as usize);
        }
    }
    Some(base)
}
