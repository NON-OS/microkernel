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

//! A boot with too little memory free for one kept file: the load leaves that
//! file out of the boot and counts it, loads every other file, calls nothing
//! damaged, and says it in plain words; the file stays on the disk whole, so
//! a boot with the memory loads it. Failing the whole load for it left every
//! package unavailable. An allocator in front of the system one refuses any
//! block past a size while armed, as a heap with no room left would.

use std::alloc::{GlobalAlloc, Layout as Mem, System};
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

use fs_proofs::blk::load::rate::short_line;
use fs_proofs::blk::load::{Load, Step};

// The store images of the unit proofs, mounted whole and exported, so the
// helpers this file does not call are not dead code.
#[path = "../src/vfs_disk/fixture.rs"]
pub mod fixture;

use fixture::{bytes, image, install, refs, Layout};

/// The largest block handed out while armed; usize::MAX is unarmed.
static LIMIT: AtomicUsize = AtomicUsize::new(usize::MAX);

struct Tight;

// SAFETY: every block handed out comes from System and goes back to it with
// the same layout; this allocator only refuses first.
unsafe impl GlobalAlloc for Tight {
    unsafe fn alloc(&self, layout: Mem) -> *mut u8 {
        if layout.size() > LIMIT.load(SeqCst) {
            return core::ptr::null_mut();
        }
        // SAFETY: the `alloc` request of the caller, passed to System unchanged.
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Mem) {
        // SAFETY: `p` came from System through `alloc` above, with this layout.
        unsafe { System.dealloc(p, layout) }
    }
}

#[global_allocator]
static TIGHT: Tight = Tight;

/// Every name the load staged, the count it called damaged and the count
/// it left out for memory.
fn load() -> (Vec<String>, usize, usize) {
    let mut load = Load::begin().expect("the store's table reads");
    loop {
        match load.step_for(8) {
            Step::More => {}
            Step::Done(staged, refused) => {
                let names = staged.into_iter().map(|e| e.name).collect();
                return (names, refused, load.short_of_memory());
            }
            Step::Failed(e) => panic!("the load failed whole: {e:?}"),
        }
    }
}

#[test]
fn a_file_the_memory_cannot_hold_is_left_out_and_the_rest_load() {
    let files = vec![
        (String::from("/kept/small"), bytes(1, 300)),
        (String::from("/kept/big"), bytes(2, 2 << 20)),
        (String::from("/kept/after"), bytes(3, 4096)),
    ];
    install(&image(&refs(&files), Layout::Packer));

    LIMIT.store(1 << 20, SeqCst);
    let (names, damaged, short) = load();
    LIMIT.store(usize::MAX, SeqCst);
    assert_eq!(names, ["/kept/small", "/kept/after"], "every file that fits loads");
    assert_eq!(damaged, 0, "a file left out for memory is not called damaged");
    assert_eq!(short, 1);

    // The next boot with the memory finds it whole on the disk.
    let (names, damaged, short) = load();
    assert_eq!(names, ["/kept/small", "/kept/big", "/kept/after"]);
    assert_eq!((damaged, short), (0, 0));
}

#[test]
fn the_line_says_how_many_were_left_out_in_plain_words() {
    assert_eq!(short_line(0), None);
    let one = short_line(1).expect("said");
    assert!(
        one.starts_with("[VFSD] 1 kept file left out of this boot: too little memory"),
        "{one}"
    );
    assert!(one.ends_with("it stays on the disk, whole\n"), "{one}");
    let three = short_line(3).expect("said");
    assert!(three.starts_with("[VFSD] 3 kept files left out"), "{three}");
    assert!(three.ends_with("they stay on the disk, whole\n"), "{three}");
}
