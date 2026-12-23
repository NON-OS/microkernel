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

//! `MkMmap`, `MkMunmap` and `MkYield` for libc's heap on the host: maps from one
//! arena by a cursor that only moves up, so consecutive maps meet, each zeroed.
//! A test can refuse maps from some call on or over a length, gap a page, and
//! read every map's length. An unmapped range is filled with 0xEE and, as in
//! the kernel, maps again at its address, whole or in part, or serves a map
//! that names none, first fit, unless a test says another mapping took it.

use std::alloc::{alloc_zeroed, Layout};
use std::sync::{Mutex, OnceLock};

const ARENA: usize = 512 << 20;
const ENOMEM: isize = -12;
const EINVAL: isize = -22;

struct Kernel {
    cursor: usize,
    maps: Vec<usize>,
    /// The map, counted from 1 since `reset`, from which every one is refused.
    refuse_from: Option<usize>,
    /// The map, counted from 1, that lands a page past the last.
    gap: Option<usize>,
    /// Maps longer than this are refused, as a kernel short of one long run.
    longest: Option<usize>,
    /// Ranges unmapped and not mapped since, as (base, length).
    gone: Vec<(usize, usize)>,
}

const FRESH: Kernel = Kernel {
    cursor: 0,
    maps: Vec::new(),
    refuse_from: None,
    gap: None,
    longest: None,
    gone: Vec::new(),
};

impl Kernel {
    /// `len` bytes at `at` are unmapped no more.
    fn fill(&mut self, at: usize, len: usize) {
        let Some(i) = self.gone.iter().position(|g| g.0 <= at && at + len <= g.0 + g.1) else {
            return;
        };
        let (base, held) = self.gone.swap_remove(i);
        let (before, after) = (at - base, base + held - at - len);
        self.gone.extend([(base, before), (at + len, after)].into_iter().filter(|g| g.1 > 0));
    }
}

static KERNEL: Mutex<Kernel> = Mutex::new(FRESH);

fn arena() -> usize {
    static BASE: OnceLock<usize> = OnceLock::new();
    // SAFETY: a valid layout; the arena is never freed, as a capsule's pages last its run.
    *BASE.get_or_init(
        || unsafe { alloc_zeroed(Layout::from_size_align(ARENA, 4096).unwrap()) } as usize
    )
}

/// Start the arena over, with no refusal and no gap (under the growth tests' lock).
pub fn reset() {
    *KERNEL.lock().unwrap() = Kernel { cursor: arena(), ..FRESH };
}

/// From the next map on: forget the maps so far, refuse from the `refuse_from`th,
/// gap a page before the `gap`th. The cursor stays: nothing is handed out twice.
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
    let hole = match addr as usize {
        0 => k.gone.iter().filter(|g| g.1 >= len).map(|g| g.0).min(),
        a => k.gone.iter().any(|g| g.0 <= a && a + len <= g.0 + g.1).then_some(a),
    };
    if !addr.is_null() && hole.is_none() {
        return EINVAL as *mut u8;
    }
    if let Some(at) = hole.filter(|_| !refused && len > 0) {
        k.fill(at, len);
        // SAFETY: a range of the arena unmapped before, mapped again.
        unsafe { core::ptr::write_bytes(at as *mut u8, 0, len) };
        return at as *mut u8;
    }
    if len == 0 || refused || k.cursor + len > arena() + ARENA {
        return ENOMEM as *mut u8;
    }
    let at = k.cursor;
    k.cursor += len.next_multiple_of(4096);
    // SAFETY: [at, at + len) lies inside the arena, handed out once until reset.
    unsafe { core::ptr::write_bytes(at as *mut u8, 0, len) };
    at as *mut u8
}

pub fn mk_munmap(addr: *mut u8, len: usize) -> i64 {
    KERNEL.lock().unwrap().gone.push((addr as usize, len));
    // SAFETY: every range unmapped here was mapped from the arena before.
    unsafe { core::ptr::write_bytes(addr, 0xEE, len) };
    0
}

/// Another mapping took the page at `addr`, if it is unmapped.
pub fn occupy(addr: usize) {
    KERNEL.lock().unwrap().fill(addr, 4096);
}

pub fn mk_yield() -> i64 {
    std::thread::yield_now();
    0
}
