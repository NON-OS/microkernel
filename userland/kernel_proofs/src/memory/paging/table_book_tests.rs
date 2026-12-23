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

//! The page-table pool's book: frames only from blocks it holds, each once
//! until given back, a request to grow when full, a refusal at its limit,
//! and the 2 MiB block carved out of an unaligned run.

use super::table_book::{carve, Book, Taken, BLOCK, FRAMES, MAX_BLOCKS};

#[test]
fn a_new_book_asks_to_grow_and_takes_only_aligned_blocks() {
    let mut b = Book::new();
    assert_eq!(b.take(), Taken::Grow);
    assert!(!b.add(0x20_1000), "unaligned");
    assert!(b.add(0x20_0000));
    assert!(!b.add(0x20_0000), "held already");
    assert_eq!(b.take(), Taken::Frame(0x20_0000));
    assert_eq!(b.take(), Taken::Frame(0x20_1000));
}

#[test]
fn every_frame_of_a_block_is_handed_out_once_then_it_asks_again() {
    let mut b = Book::new();
    b.add(4 * BLOCK);
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..FRAMES {
        let Taken::Frame(pa) = b.take() else { panic!("a block holds 512") };
        assert!(pa >= 4 * BLOCK && pa < 5 * BLOCK && pa % 4096 == 0);
        assert!(seen.insert(pa), "{pa:#x} twice");
    }
    assert_eq!(b.take(), Taken::Grow);
    assert!(b.give(4 * BLOCK + 0x7000));
    assert_eq!(b.take(), Taken::Frame(4 * BLOCK + 0x7000), "a frame given back is taken again");
}

#[test]
fn only_a_frame_in_use_in_a_held_block_is_given_back() {
    let mut b = Book::new();
    b.add(BLOCK);
    let Taken::Frame(pa) = b.take() else { panic!() };
    assert!(!b.give(3 * BLOCK), "a block not held");
    assert!(!b.give(pa + 8), "not a frame start");
    assert!(!b.give(pa + 4096), "free already");
    assert!(b.give(pa));
    assert!(!b.give(pa), "given twice");
    assert!(b.holds(pa) && !b.holds(BLOCK - 4096));
}

#[test]
fn at_its_limit_the_book_refuses_and_never_grows() {
    let mut b = Book::new();
    for i in 0..MAX_BLOCKS as u64 {
        assert!(b.add((i + 1) * BLOCK));
        for _ in 0..FRAMES {
            assert!(matches!(b.take(), Taken::Frame(_)));
        }
    }
    assert_eq!(b.take(), Taken::Full);
    assert!(!b.add((MAX_BLOCKS as u64 + 1) * BLOCK), "no room");
    assert_eq!(b.blocks().len(), MAX_BLOCKS);
}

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
