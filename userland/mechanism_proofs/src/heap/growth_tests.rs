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

//! the heap growth of libc (heap/growth.rs) over host memory: a full heap growing
//! and its new blocks usable, the cap never passed, a refused map answered
//! with a null and no panic, frees going back to their region, and `grow`
//! raising the cap. The step and the region table: growth_step_tests.rs.

use core::alloc::{GlobalAlloc, Layout};
use core::ptr::null_mut;
use std::sync::{Mutex, MutexGuard};

use super::growth;
use super::zero_on_free::ZeroOnFree;
use crate::mem::{from_now, maps, mk_mmap, reset};

const KIB: usize = 1 << 10;
const MIB: usize = 1 << 20;
/// The growth state and the host kernel are process wide: one test at a time.
static SERIAL: Mutex<()> = Mutex::new(());

/// One test at a time over the growth state, which is left with no cap, so
/// no heap outside these tests grows.
pub(crate) struct Serial {
    _held: MutexGuard<'static, ()>,
}

impl Drop for Serial {
    fn drop(&mut self) {
        growth::bound(0, 0);
    }
}

pub(crate) fn serial() -> Serial {
    Serial { _held: SERIAL.lock().unwrap_or_else(|e| e.into_inner()) }
}

/// A heap bound as init_sized binds it: `floor` mapped, growing to `cap`.
pub(crate) fn heap(floor: usize, cap: usize) -> &'static ZeroOnFree {
    reset();
    let h: &'static ZeroOnFree = Box::leak(Box::new(ZeroOnFree::empty()));
    let base = mk_mmap(null_mut(), floor, 3, 0x22, -1, 0);
    // SAFETY: fresh zeroed host memory of `floor` bytes that is never freed.
    unsafe { h.init(base, floor) };
    growth::bound(floor, cap);
    from_now(None, None);
    h
}

pub(crate) fn take(h: &ZeroOnFree, bytes: usize) -> *mut u8 {
    // SAFETY: a nonzero size in a valid layout.
    unsafe { h.alloc(Layout::from_size_align(bytes, 16).unwrap()) }
}

#[test]
fn a_full_heap_grows_once_and_the_new_blocks_are_whole() {
    let _s = serial();
    let h = heap(64 * KIB, MIB);
    let blocks: Vec<*mut u8> = (0..4).map(|_| take(h, 32 * KIB)).collect();
    assert!(blocks.iter().all(|b| !b.is_null()));
    assert_eq!(maps(), vec![MIB - 64 * KIB], "one step, to the cap");
    for &b in &blocks {
        // SAFETY: each block is 32 KiB the heap handed out.
        unsafe { b.write_bytes(0xA5, 32 * KIB) };
    }
}

#[test]
fn the_cap_is_never_passed_and_its_end_is_a_null() {
    let _s = serial();
    let h = heap(64 * KIB, MIB);
    let got = (0..64).map(|_| take(h, 64 * KIB)).take_while(|b| !b.is_null()).count();
    assert!(got * 64 * KIB <= MIB && got >= 12, "{got} blocks");
    assert!(take(h, 64 * KIB).is_null());
    assert!(64 * KIB + maps().iter().sum::<usize>() <= MIB, "{:?}", maps());
}

#[test]
fn a_refused_map_is_a_null_not_a_panic() {
    let _s = serial();
    let h = heap(64 * KIB, 64 * MIB);
    from_now(Some(1), None);
    assert!(take(h, 128 * KIB).is_null());
    let a = maps();
    assert!(a.windows(2).all(|w| w[1] < w[0]) && a[a.len() - 1] < 256 * KIB, "halved: {a:?}");
    assert!(!take(h, 16 * KIB).is_null(), "the floor still serves");
}

#[test]
fn a_freed_block_goes_back_and_serves_again_without_a_map() {
    let _s = serial();
    let h = heap(64 * KIB, MIB);
    let l = Layout::from_size_align(96 * KIB, 16).unwrap();
    // SAFETY: a valid layout; the block is freed in the layout it was taken in.
    let b = unsafe { h.alloc(l) };
    assert!(!b.is_null());
    let mapped = maps();
    // SAFETY: `b` came from `h.alloc(l)` above, non-null, freed once in `l`.
    unsafe { h.dealloc(b, l) };
    // SAFETY: `l` is a valid nonzero layout, freed by the test below.
    let again = unsafe { h.alloc(l) };
    assert_eq!((again, maps()), (b, mapped));
}

#[test]
fn grow_by_hand_raises_the_cap() {
    let _s = serial();
    let h = heap(64 * KIB, 64 * KIB);
    assert!(take(h, 128 * KIB).is_null(), "the cap is the floor");
    assert_eq!(growth::by_hand(h.regions(), MIB), Ok(()));
    assert!(!take(h, 128 * KIB).is_null());
}
