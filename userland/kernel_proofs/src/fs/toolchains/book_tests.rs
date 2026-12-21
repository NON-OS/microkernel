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

//! The book of hashes: one reader at a time, a failed read given back, a
//! refusal for the boot, hashes once held kept; and a checked chunk is the
//! buffer its check saw.

use super::book::{Book, Look};
use super::checked::Checked;

#[test]
fn a_refusal_is_for_the_boot_and_hashes_once_held_stay() {
    let mut b: Book<u8> = Book::new(2);
    assert_eq!(b.look(0), Look::Unread);
    assert_eq!(b.look(2), Look::Refused, "a bundle past the list");
    assert_eq!(b.hold(0, 1), Look::Unread, "hashes held that no claim read");
    assert_eq!(b.claim(0, 1, None), Look::Unread);
    assert_eq!(b.hold(0, 1), Look::Held(1));
    assert_eq!(b.hold(0, 2), Look::Held(1), "held hashes replaced");
    assert_eq!(b.claim(0, 1, None), Look::Held(1));
    assert!(b.refuse(1));
    assert!(!b.refuse(1), "a second refusal said as the first");
    assert_eq!(b.claim(1, 1, None), Look::Refused, "a refused bundle read again");
    assert_eq!(b.hold(1, 3), Look::Refused, "a refusal undone");
    b.release(1, 1);
    assert_eq!(b.look(1), Look::Refused, "a refusal undone by a release");
    assert!(!b.refuse(5));
}

#[test]
fn one_caller_reads_the_hashes_and_a_failed_read_is_given_back() {
    let mut b: Book<u8> = Book::new(1);
    assert_eq!(b.claim(0, 1, None), Look::Unread, "the first caller is not told to read");
    assert_eq!(b.claim(0, 2, None), Look::Reading(1), "a second caller reads as well");
    b.release(0, 2);
    assert_eq!(b.look(0), Look::Reading(1), "a claim given back by another thread");
    b.release(0, 1);
    assert_eq!(b.claim(0, 2, None), Look::Unread, "a failed read held the claim");
    assert_eq!(b.hold(0, 4), Look::Held(4));
    b.release(0, 2);
    assert_eq!(b.look(0), Look::Held(4), "a release dropped held hashes");
}

#[test]
fn the_claim_of_a_dead_thread_is_taken_over_or_given_back_at_its_death() {
    let mut b: Book<u8> = Book::new(2);
    assert_eq!(b.claim(0, 9, None), Look::Unread);
    assert_eq!(b.claim(1, 9, None), Look::Unread);
    assert_eq!(b.claim(0, 1, Some(8)), Look::Reading(9), "a live claim taken over");
    assert_eq!(b.claim(0, 1, Some(9)), Look::Unread, "a dead claimant held the claim");
    assert_eq!(b.look(0), Look::Reading(1));
    b.forget(1);
    b.forget(3);
    assert_eq!(b.look(1), Look::Reading(9), "the death of another gave the claim back");
    b.forget(9);
    assert_eq!((b.look(0), b.look(1)), (Look::Unread, Look::Unread), "a death kept a claim");
    assert_eq!(b.claim(1, 2, None), Look::Unread);
    assert_eq!(b.hold(1, 5), Look::Held(5), "the next caller could not read");
    b.forget(2);
    assert_eq!(b.look(1), Look::Held(5), "a death dropped held hashes");
}

#[test]
fn a_checked_chunk_is_the_buffer_its_check_saw() {
    let bytes = vec![1u8, 2, 3];
    let at = bytes.as_ptr();
    let mut seen = Vec::new();
    let c = Checked::of(bytes, |b| {
        seen.extend_from_slice(b);
        true
    });
    let held = c.map(Checked::into_bytes).expect("passed");
    assert_eq!((held.as_ptr(), seen.as_slice()), (at, &[1u8, 2, 3][..]));
    assert!(Checked::of(vec![9], |_| false).is_none(), "a failed check passed");
}
