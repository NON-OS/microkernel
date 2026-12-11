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

//! `MkMmap`, `MkMunmap` and `MkYield` for the heap of libc on the host. Maps come
//! from one arena by a cursor that only moves up, as the kernel per-process
//! allocator hands out ranges, so consecutive maps meet; each is zeroed, as
//! the kernel are. A test can refuse every map from some call on, leave a
//! gap of a page before one, refuse maps over a length, and read the length
//! of every map.

use std::alloc::{alloc_zeroed, Layout};
use std::sync::{Mutex, OnceLock};

const ARENA: usize = 512 << 20;
const ENOMEM: isize = -12;

struct Kernel {
    cursor: usize,
    maps: Vec<usize>,
    /// The map, counted from 1 since `reset`, from which every one is refused.
    refuse_from: Option<usize>,
    /// The map, counted from 1, that lands a page past the last.
    gap: Option<usize>,
    /// Maps longer than this are refused, as a kernel short of one long run.
    longest: Option<usize>,
}

static KERNEL: Mutex<Kernel> =
    Mutex::new(Kernel { cursor: 0, maps: Vec::new(), refuse_from: None, gap: None, longest: None });

fn arena() -> usize {
    static BASE: OnceLock<usize> = OnceLock::new();
    // SAFETY: a nonzero size and a page alignment make the layout valid; the
    // arena is never freed, as the pages of a capsule last its run.
    *BASE.get_or_init(
        || unsafe { alloc_zeroed(Layout::from_size_align(ARENA, 4096).unwrap()) } as usize
    )
}

/// Start the arena over, with no refusal and no gap. A test holds the growth
/// tests' lock while it uses what it maps.
pub fn reset() {
    *KERNEL.lock().unwrap() =
        Kernel { cursor: arena(), maps: Vec::new(), refuse_from: None, gap: None, longest: None };
}

/// From the next map on: forget the maps so far, refuse from the
/// `refuse_from`th and leave the gap of a page before the `gap`th. The cursor
/// stays, so nothing mapped already is handed out again.
pub fn from_now(refuse_from: Option<usize>, gap: Option<usize>) {
    let mut k = KERNEL.lock().unwrap();
    k.maps.clear();
    (k.refuse_from, k.gap) = (refuse_from, gap);
}

/// Refuse every map longer than `bytes` from now on (None: none).
pub fn longest(bytes: Option<usize>) {
    KERNEL.lock().unwrap().longest = bytes;
}

/// The length of every map since `reset`, refused ones included.
pub fn maps() -> Vec<usize> {
    KERNEL.lock().unwrap().maps.clone()
}

pub fn mk_mmap(addr: *mut u8, len: usize, _prot: i32, _flags: i32, _fd: i32, _off: i64) -> *mut u8 {
    let mut k = KERNEL.lock().unwrap();
    k.maps.push(len);
    let n = k.maps.len();
    if k.cursor == 0 {
        k.cursor = arena();
    }
    if k.gap == Some(n) {
        k.cursor += 4096;
    }
    let refused = k.refuse_from.is_some_and(|r| n >= r) || k.longest.is_some_and(|l| len > l);
    if !addr.is_null() || len == 0 || refused || k.cursor + len > arena() + ARENA {
        return ENOMEM as *mut u8;
    }
    let at = k.cursor;
    k.cursor += len.next_multiple_of(4096);
    // SAFETY: [at, at + len) lies inside the arena, handed out once until reset.
    unsafe { core::ptr::write_bytes(at as *mut u8, 0, len) };
    at as *mut u8
}

pub fn mk_munmap(_addr: *mut u8, _len: usize) -> i64 {
    0
}

pub fn mk_yield() -> i64 {
    std::thread::yield_now();
    0
}
