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

//! A review is kept read and checked whole, only for a release the market
//! lists, one per listing and key: a key replaces its review only with one
//! written later. A copied receipt blocks nobody.

use nonos_review::Refused;

use super::fixture::{listed, signed, texts};
use crate::reviews_book::{Book, NotPut};

#[test]
fn reviews_are_served_the_last_to_arrive_first() {
    let mut book = Book::default();
    assert!(book.put(&signed(1, "community.notes", 1, 200), listed).is_ok());
    assert!(book.put(&signed(2, "community.notes", 2, 100), listed).is_ok());
    assert_eq!(texts(&book, "community.notes"), vec![(2, 100), (1, 200)], "arrival, not claim");
    assert!(book.of(b"community.other").is_empty());
}

#[test]
fn bytes_that_are_not_a_review_are_never_kept() {
    let mut book = Book::default();
    let mut forged = signed(1, "community.notes", 1, 100);
    let last = forged.len() - 1;
    forged[last] ^= 1;
    assert_eq!(book.put(&forged, listed), Err(NotPut::Refused(Refused::Signature)));
    assert_eq!(book.put(b"NRV1", listed), Err(NotPut::Refused(Refused::Length)));
    assert!(book.records().is_empty());
}

#[test]
fn a_review_of_a_release_not_listed_is_not_kept() {
    let mut book = Book::default();
    let none = |_: &[u8], _: &[u8; 32]| false;
    assert_eq!(book.put(&signed(1, "community.notes", 1, 100), none), Err(NotPut::Unlisted));
}

#[test]
fn the_same_review_again_is_held() {
    let mut book = Book::default();
    let r = signed(1, "community.notes", 1, 100);
    assert!(book.put(&r, listed).is_ok());
    assert_eq!(book.put(&r, listed), Err(NotPut::Held), "a replay");
    assert_eq!(book.records().len(), 1);
}

#[test]
fn a_copied_receipt_blocks_no_other_key() {
    let mut book = Book::default();
    assert!(book.put(&signed(1, "community.notes", 9, 300), listed).is_ok());
    assert!(book.put(&signed(2, "community.notes", 9, 100), listed).is_ok(), "the same receipt");
    assert_eq!(book.of(b"community.notes").len(), 2);
}

#[test]
fn a_key_replaces_its_review_only_with_a_later_one() {
    let mut book = Book::default();
    assert!(book.put(&signed(1, "community.notes", 9, 100), listed).is_ok());
    assert!(book.put(&signed(2, "community.notes", 8, 150), listed).is_ok());
    for not_later in [50, 100] {
        let r = signed(1, "community.notes", 7, not_later);
        assert_eq!(book.put(&r, listed), Err(NotPut::Held), "written at {not_later}");
    }
    assert!(book.put(&signed(1, "community.notes", 7, 200), listed).is_ok());
    assert_eq!(texts(&book, "community.notes"), vec![(1, 200), (2, 150)], "the old one gone");
    assert!(book.put(&signed(1, "community.other", 7, 10), listed).is_ok(), "another listing");
}
