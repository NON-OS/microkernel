// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! No copy of a shown passphrase is left in memory given back: every block
//! freed while a frame with one is drawn is read for it first.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use nonos_brand::screen::letters::Letters;
use setup_screen_proofs::server::order::NETWORK;

use crate::filled::heard;
use crate::steps::frame;

const PASS: &[u8] = b"correct horse battery";

struct Reading;

thread_local! {
    static WATCH: Cell<bool> = const { Cell::new(false) };
    static LEFT: Cell<usize> = const { Cell::new(0) };
}

#[global_allocator]
static HEAP: Reading = Reading;

// SAFETY: every call goes to the system allocator as it came.
unsafe impl GlobalAlloc for Reading {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the caller keeps the contract of `alloc`.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        // A frame is far larger than any text.
        if WATCH.try_with(Cell::get) == Ok(true) && layout.size() < 4096 {
            let held = |i: usize| {
                // SAFETY: the block is still `layout.size()` bytes at `at`,
                // and `i + 6` stays under that.
                (0..6).all(|n| unsafe { at.add(i + n).read_volatile() } == PASS[n])
            };
            if (0..(layout.size() + 1).saturating_sub(6)).any(held) {
                LEFT.set(LEFT.get() + 1);
            }
        }
        // SAFETY: the caller keeps the contract of `dealloc`.
        unsafe { System.dealloc(at, layout) }
    }
}

fn left_by(work: impl FnOnce()) -> usize {
    LEFT.set(0);
    WATCH.set(true);
    work();
    WATCH.set(false);
    LEFT.get()
}

#[test]
fn a_shown_passphrase_leaves_no_copy() {
    assert!(left_by(|| drop(String::from_utf8(PASS.to_vec()))) > 0, "the heap is read");
    assert_eq!(left_by(|| drop(Letters::of(PASS))), 0);
    let left = left_by(|| {
        let shot = frame(NETWORK, 1280, 720, |c| {
            heard(c);
            (c.net.sel, c.net.typing, c.net.show) = (1, true, true);
            c.net.pass[..PASS.len()].copy_from_slice(PASS);
            c.net.pass_len = PASS.len();
        });
        assert!(shot.w == 1280);
    });
    assert_eq!(left, 0, "blocks freed with it in them");
}

/// A long one shows its end, as much as the bar holds.
#[test]
fn a_long_line_shows_its_end() {
    let of = |s: &[u8], room: usize| Letters::of(s).end(|s| s.chars().count() <= room).to_string();
    assert_eq!(of(b"abcdef", 3), "def");
    assert_eq!(of(b"caf\xE9s", 2), "\u{E9}s");
    assert_eq!((of(b"ab", 3), of(b"", 3)), ("ab".into(), String::new()));
}
