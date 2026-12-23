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

//! Growing the page-table pool: the block carved from an unaligned run, and
//! a table refused when the pool cannot grow, never taken elsewhere.

use super::table_book::{Book, BLOCK, FRAMES, MAX_BLOCKS};
use super::table_grow::{carve, take_or_grow};
use std::cell::RefCell;

#[test]
fn a_block_is_carved_from_an_unaligned_run() {
    let (base, head, tail) = carve(0x20_3000, 1023).expect("1023 frames hold a block");
    assert_eq!(base, 0x40_0000);
    assert_eq!(head, (0x20_3000, (0x40_0000 - 0x20_3000) / 4096));
    assert_eq!(tail, (0x60_0000, (0x20_3000 + 1023 * 4096 - 0x60_0000) / 4096));
    assert_eq!(head.1 + 512 + tail.1, 1023, "every frame of the run is accounted for");
    assert_eq!(carve(0x40_0000, 512), Some((0x40_0000, (0x40_0000, 0), (0x60_0000, 0))));
    assert_eq!(carve(0x20_3000, 512), None, "512 unaligned frames hold none");
    assert_eq!(carve(u64::MAX - 4095, 1023), None);
}

#[test]
fn a_table_is_refused_when_the_pool_cannot_grow_never_taken_elsewhere() {
    let b = RefCell::new(Book::new());
    let mut undone = Vec::new();
    assert_eq!(take_or_grow(|| b.borrow_mut(), || None, |x| undone.push(x)), None, "no free run");
    assert!(b.borrow().blocks().is_empty());
    assert_eq!(
        take_or_grow(|| b.borrow_mut(), || Some(0x20_3000), |x| undone.push(x)),
        None,
        "unaligned"
    );
    assert_eq!(undone, vec![0x20_3000], "the refused block is given back");
    let got = take_or_grow(|| b.borrow_mut(), || Some(0x40_0000), |_| panic!("kept"));
    assert_eq!(got, Some(0x40_0000));
    for _ in 1..FRAMES {
        assert!(take_or_grow(|| b.borrow_mut(), || panic!("a frame is free"), |_| ()).is_some());
    }
    let mut asked = 0;
    assert_eq!(
        take_or_grow(
            || b.borrow_mut(),
            || {
                asked += 1;
                None
            },
            |_| ()
        ),
        None
    );
    assert_eq!(asked, 1, "grown only when every frame is in use");
}

#[test]
fn a_full_book_refuses_without_asking_to_grow() {
    let mut b = Book::new();
    for i in 0..MAX_BLOCKS as u64 {
        b.add((i + 1) * BLOCK);
        for _ in 0..FRAMES {
            b.take();
        }
    }
    let b = RefCell::new(b);
    assert_eq!(
        take_or_grow(|| b.borrow_mut(), || panic!("never grown past its limit"), |_| ()),
        None
    );
}

#[test]
fn the_book_is_not_lent_while_the_pool_grows() {
    let b = RefCell::new(Book::new());
    let grow = || b.try_borrow_mut().is_ok().then_some(0x40_0000);
    assert_eq!(take_or_grow(|| b.borrow_mut(), grow, |_| panic!("kept")), Some(0x40_0000));
}
