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

use super::bins::{Taken, CLASSES, KEEP};
use super::front::Front;
use super::tests::{block, heap};

#[test]
fn a_class_keeps_no_more_than_its_share() {
    let size = CLASSES[6];
    let (mut mem, _) = heap(KEEP / size + 1, size);
    let front = Front::new();
    for i in 0..KEEP / size {
        // SAFETY: each is a distinct `size`-byte block of `mem` the test gives up,
        // what `push` asks of a freed block of class 6.
        assert!(unsafe { front.push(6, block(&mut mem, size, i)) });
    }
    // SAFETY: the last block `heap` made room for, given up like the rest.
    assert!(!unsafe { front.push(6, block(&mut mem, size, KEEP / size)) }, "kept past KEEP");
}

#[test]
fn a_link_overwritten_after_free_drops_the_list_instead_of_handing_it_out() {
    let (mut mem, ours) = heap(2, 64);
    let front = Front::new();
    let (a, b) = (block(&mut mem, 64, 0), block(&mut mem, 64, 1));
    // SAFETY: `a` and `b` are distinct 64-byte blocks of `mem` the test
    // gives up, as `push` asks.
    unsafe { (front.push(0, a), front.push(0, b)) };
    // SAFETY: `b + 8` lies inside b 64 bytes of the live `mem`, 8-aligned;
    // overwriting the link there is the corruption the test models.
    unsafe { (b.add(8) as *mut usize).write(0x1000) };
    // SAFETY: every block pushed to class 0 was 64 bytes of `mem`, which
    // `ours` names as the heap.
    assert!(matches!(unsafe { front.pop(0, &ours) }, Taken::Broken));
    // SAFETY: as above, and the broken list was dropped rather than walked.
    assert!(matches!(unsafe { front.pop(0, &ours) }, Taken::Empty), "the broken list survived");
}

#[test]
fn a_new_front_passes_no_size_over_in_the_first_region() {
    use core::sync::atomic::Ordering;
    assert_eq!(Front::new().first_short.load(Ordering::Relaxed), usize::MAX);
}
