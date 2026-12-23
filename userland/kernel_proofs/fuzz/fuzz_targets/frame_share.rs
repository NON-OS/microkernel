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

//! Any run of maps, unmaps and freed address spaces through the count of
//! MkMmap's share (src/syscall/microkernel/memory/frame_share/book.rs, as it
//! ships), against a plain map of what each space holds: a charge is taken
//! exactly when it keeps the space at or under the limit and the book has
//! room for it, a refused charge changes nothing, an unmap never takes a
//! space below none, a freed space holds nothing, and no space's count
//! moves for another's call.

#![no_main]

extern crate alloc;

use alloc::collections::BTreeMap;
use libfuzzer_sys::fuzz_target;

#[path = "../../../../src/syscall/microkernel/memory/frame_share/book.rs"]
mod book;

use book::Book;

const SLOTS: usize = 4;
const SPACES: u32 = 6;

fuzz_target!(|data: &[u8]| {
    let Some((&l, steps)) = data.split_first() else { return };
    let limit = u64::from(l) * 4;
    let mut b: Book<SLOTS> = Book::new();
    let mut model: BTreeMap<u32, u64> = BTreeMap::new();
    for s in steps.chunks_exact(3) {
        let asid = u32::from(s[1]) % SPACES;
        let pages = u64::from(s[2]) * if s[0] & 0x80 != 0 { 1 << 40 } else { 1 };
        match s[0] % 3 {
            0 => {
                let held = model.get(&asid).copied().unwrap_or(0);
                let room = model.contains_key(&asid) || model.len() < SLOTS;
                let takes =
                    pages == 0 || (room && held.checked_add(pages).is_some_and(|n| n <= limit));
                assert_eq!(b.charge(asid, pages, limit), takes, "charge {asid} {pages} of {limit}");
                if takes && pages > 0 {
                    model.insert(asid, held + pages);
                }
            }
            1 => {
                b.uncharge(asid, pages);
                if let Some(held) = model.get_mut(&asid) {
                    *held = held.saturating_sub(pages);
                    if *held == 0 {
                        model.remove(&asid);
                    }
                }
            }
            _ => {
                b.forget(asid);
                model.remove(&asid);
            }
        }
        for a in 0..SPACES {
            assert_eq!(b.held(a), model.get(&a).copied().unwrap_or(0), "space {a}");
        }
    }
});
