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

//! Each address space holds at most half the machine's memory through
//! MkMmap: what one process maps leaves the other half for the rest, so a
//! process past its share is refused ENOMEM and no other is. Counted by
//! ASID (book.rs): charged by mmap.rs, given back by munmap.rs, forgotten
//! when the space's tables are freed (process/address_space/lifecycle).

mod book;

use book::Book;

use super::consts::PAGE_SIZE;

/// One count per address space the machine can hold: no more spaces than
/// tasks, so the book never fills.
const SPACES: usize = crate::process::core::table::MAX_TASKS;

static BOOK: spin::Mutex<Book<SPACES>> = spin::Mutex::new(Book::new());

/// The most pages one address space may hold through MkMmap.
fn limit() -> u64 {
    crate::memory::phys::allocator::phys_total_memory() / PAGE_SIZE as u64 / 2
}

/// `pages` charged to `asid`; false when that takes it past its share.
pub(super) fn charge(asid: u32, pages: u64) -> bool {
    let limit = limit();
    let mut book = BOOK.lock();
    if book.charge(asid, pages, limit) {
        return true;
    }
    let held = book.held(asid);
    drop(book);
    // Said, not only refused: ENOMEM alone does not say it was the share.
    let mut l = crate::sys::serial::Line::new();
    l.str(b"[MMAP] share: asid ").dec(u64::from(asid)).str(b" holds ").dec(held);
    l.str(b" pages, asked ").dec(pages).str(b", limit ").dec(limit).end();
    false
}

/// `pages` that `asid` unmapped.
pub(super) fn uncharge(asid: u32, pages: u64) {
    BOOK.lock().uncharge(asid, pages);
}

/// The tables of `asid` are freed, and with them its frames.
pub fn forget(asid: u32) {
    BOOK.lock().forget(asid);
}
