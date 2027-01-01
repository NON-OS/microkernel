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

//! The bytes of a file a family writes (held/cache/room.rs): in the heap while
//! few, in pages of their own past HEAP_MOST, each page given back once.

use core::cell::RefCell;
use std::alloc::{alloc_zeroed, dealloc, Layout};

use crate::calls::held_room::{span_for, Bytes, Source, HEAP_MOST, PAGE};

thread_local! {
    static LIVE: RefCell<Vec<(usize, usize)>> = const { RefCell::new(Vec::new()) };
    static MADE: RefCell<usize> = const { RefCell::new(0) };
    static MOST: RefCell<usize> = const { RefCell::new(usize::MAX) };
}

struct Host;

impl Source for Host {
    fn fresh(span: usize) -> Option<*mut u8> {
        assert!(span > 0 && span.is_multiple_of(PAGE));
        if span > MOST.with(|m| *m.borrow()) {
            return None;
        }
        // SAFETY: the layout is not zero sized; a null answer is checked.
        let at = unsafe { alloc_zeroed(Layout::from_size_align(span, PAGE).unwrap()) };
        assert!(!at.is_null());
        LIVE.with(|l| l.borrow_mut().push((at as usize, span)));
        MADE.with(|m| *m.borrow_mut() += 1);
        Some(at)
    }

    fn back(at: *mut u8, span: usize) {
        LIVE.with(|l| {
            let mut live = l.borrow_mut();
            let i = live.iter().position(|e| *e == (at as usize, span)).expect("made, once");
            live.remove(i);
        });
        // SAFETY: `fresh` made it with this layout, and it was live until now.
        unsafe { dealloc(at, Layout::from_size_align(span, PAGE).unwrap()) };
    }
}

fn live() -> usize {
    LIVE.with(|l| l.borrow().len())
}

fn byte(i: usize) -> u8 {
    (i * 7 + i / 251) as u8
}

/// A library of 33 MB written 8 KiB at a time, as `ar` writes one.
#[test]
fn a_large_file_written_in_pieces_keeps_every_byte_and_is_moved_seldom() {
    const LEN: usize = 33 << 20;
    let mut b: Bytes<Host> = Bytes::new(Vec::new());
    for at in (0..LEN).step_by(8192) {
        assert!(b.grow(at + 8192));
        b[at..at + 8192].iter_mut().enumerate().for_each(|(i, x)| *x = byte(at + i));
        assert_eq!(live(), usize::from(at + 8192 > HEAP_MOST), "one run of pages, past the heap");
    }
    assert_eq!(b.len(), LEN);
    assert!(b.iter().enumerate().all(|(i, x)| *x == byte(i)));
    assert!(MADE.with(|m| *m.borrow()) <= 6, "half as many again at each move");
    drop(b);
    assert_eq!(live(), 0, "given back");
}

#[test]
fn a_cut_copy_reads_zero_where_it_grows_again() {
    let mut b: Bytes<Host> = Bytes::new(vec![9; 10]);
    for len in [HEAP_MOST + 1, 100] {
        assert!(b.grow(len));
        b.fill(9);
        b.cut(4);
        assert!(b.grow(len));
        assert_eq!(b[..4], [9; 4]);
        assert!(b.len() == len && b[4..].iter().all(|x| *x == 0));
    }
    assert_eq!(live(), 1);
    assert!(b.grow(5), "never shorter");
    assert_eq!(b.len(), 100);
    b.cut(0);
    assert_eq!((b.len(), live()), (0, 0), "an emptied file keeps no pages");
}

#[test]
fn with_no_memory_it_stays_as_it_was() {
    let mut b: Bytes<Host> = Bytes::new(vec![5; 3]);
    let len = HEAP_MOST + 1;
    MOST.with(|m| *m.borrow_mut() = 0);
    assert!(!b.grow(len));
    assert_eq!(b[..], [5; 3]);
    MOST.with(|m| *m.borrow_mut() = span_for(len) - PAGE);
    assert!(b.grow(len), "just enough, when there is no room to spare");
    assert!(b.len() == len && b[..3] == [5; 3] && b[3..].iter().all(|x| *x == 0));
}

#[test]
fn the_cache_grows_its_copies_through_it() {
    const TABLE: &str = include_str!("../../../capsule_linux/src/linux/file/held/cache/table.rs");
    const CHANGE: &str = include_str!("../../../capsule_linux/src/linux/file/held/cache/change.rs");
    assert!(TABLE.contains("pub(super) data: Bytes<KernelPages>,"));
    assert!(CHANGE.contains("data.grow(len).then_some(()).ok_or(errno::ENOMEM)"));
}
