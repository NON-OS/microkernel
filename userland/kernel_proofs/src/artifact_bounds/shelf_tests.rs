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

//! The copies a call keeps (capsule_load/shelf.rs): a thread killed while
//! its copy yields leaves every copy of its call on the shelf, and its
//! teardown removes each; bytes out when the teardown runs come back to
//! the call refused, never onto the shelf of a dead thread.

use super::shelf::{Shelf, SLOTS};

fn bytes(n: usize) -> Vec<u8> {
    vec![0xA5; n]
}

fn forget_all(shelf: &mut Shelf, thread: u32) -> usize {
    let mut freed = 0;
    while let Some(b) = shelf.forget_one(thread) {
        freed += b.len();
    }
    freed
}

#[test]
fn a_thread_killed_while_its_image_copy_yields_frees_every_copy() {
    let mut shelf = Shelf::new();
    let records = [64 * 1024, 64 * 1024, 260 * 1024, 4096];
    for n in records {
        shelf.keep(70, || true, bytes(n)).expect("a slot");
    }
    let image = shelf.keep(70, || true, bytes(256 * 1024)).expect("the image");
    let other = shelf.keep(71, || true, bytes(10)).expect("another thread");
    // The kill lands in the yield after a piece: the image is back on the shelf.
    let mut out = shelf.lend(image).expect("in");
    out.extend_from_slice(&bytes(256 * 1024));
    shelf.put_back(image, out).expect("put back before the yield");
    let held = records.iter().sum::<usize>() + 512 * 1024;
    assert_eq!(shelf.held_by(70), held);
    assert_eq!(forget_all(&mut shelf, 70), held, "the teardown frees all of it");
    assert_eq!(shelf.held_by(70), 0);
    assert_eq!(shelf.held_by(71), 10, "another thread keeps its copy");
    assert_eq!(shelf.close(other).map(|b| b.len()), Some(10));
}

#[test]
fn bytes_out_at_the_teardown_are_refused_back_to_the_call() {
    let mut shelf = Shelf::new();
    let t = shelf.keep(70, || true, bytes(8)).expect("a slot");
    assert!(shelf.put_back(t, bytes(1)).is_err(), "nothing out, nothing put back over the copy");
    assert_eq!(shelf.held_by(70), 8);
    let out = shelf.lend(t).expect("in");
    assert!(shelf.lend(t).is_none(), "lent once");
    assert_eq!(shelf.forget_one(70).map(|b| b.len()), Some(0), "the slot, its bytes out");
    let back = shelf.put_back(t, out).expect_err("no slot for a dead thread");
    assert_eq!(back.len(), 8, "the call frees them itself");
    assert!(shelf.close(t).is_none());
    assert_eq!(forget_all(&mut shelf, 70), 0);
}

#[test]
fn a_thread_torn_down_already_keeps_nothing() {
    let mut shelf = Shelf::new();
    let back = shelf.keep(70, || false, bytes(8)).expect_err("torn down");
    assert_eq!(back.len(), 8);
    assert_eq!(shelf.held_by(70), 0);
}

#[test]
fn a_full_shelf_refuses_with_the_bytes_back_and_empties_at_the_teardowns() {
    let mut shelf = Shelf::new();
    for t in 0..SLOTS as u32 {
        shelf.keep(1000 + t, || true, bytes(1)).expect("a slot free");
    }
    assert_eq!(shelf.keep(5000, || true, bytes(3)).expect_err("full").len(), 3);
    (0..SLOTS as u32).for_each(|t| assert_eq!(forget_all(&mut shelf, 1000 + t), 1));
    assert!(shelf.keep(5000, || true, bytes(3)).is_ok());
}

#[test]
fn a_late_close_and_a_pid_handed_out_again_touch_only_their_own_ticket() {
    let mut shelf = Shelf::new();
    let old = shelf.keep(77, || true, bytes(100)).expect("the first 77");
    assert_eq!(forget_all(&mut shelf, 77), 100);
    let new = shelf.keep(77, || true, bytes(4)).expect("the second 77");
    assert_ne!(old, new, "no ticket twice");
    assert!(shelf.close(old).is_none(), "the late drop of the old call");
    assert!(shelf.put_back(old, bytes(1)).is_err());
    assert_eq!(shelf.held_by(77), 4, "the new copy kept");
    assert_eq!(shelf.close(new).map(|b| b.len()), Some(4));
}
