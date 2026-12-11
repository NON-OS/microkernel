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

//! The reviews file: what was kept comes back in the order it arrived, each
//! read and checked again, ahead of what arrived this boot before the file
//! was read; a record no longer a review is left out and said.

use nonos_market_proto::{parse_reviews, reviews_body};
use nonos_review::Refused;

use super::fixture::{listed, signed, texts};
use crate::reviews_book::{Book, NotPut};

fn file(book: &Book) -> Vec<u8> {
    reviews_body(&book.records()).expect("fits")
}

#[test]
fn the_file_brings_back_the_same_book() {
    let mut before = Book::default();
    for (seed, at) in [(1, 300), (2, 100), (3, 200)] {
        assert!(before.put(&signed(seed, "community.notes", seed, at), listed).is_ok());
    }
    let raw = file(&before);
    let mut after = Book::default();
    assert!(after.reload(&parse_reviews(&raw).expect("whole")).is_empty());
    assert_eq!(texts(&after, "community.notes"), texts(&before, "community.notes"));
    assert_eq!(file(&after), raw);
}

#[test]
fn what_arrived_before_the_file_was_read_comes_after_it() {
    let mut old = Book::default();
    assert!(old.put(&signed(1, "community.notes", 1, 100), listed).is_ok());
    assert!(old.put(&signed(2, "community.notes", 2, 100), listed).is_ok());
    let mut book = Book::default();
    assert!(book.put(&signed(3, "community.notes", 3, 50), listed).is_ok());
    assert!(book.put(&signed(1, "community.notes", 1, 400), listed).is_ok(), "a later one");
    assert!(book.reload(&old.records()).is_empty());
    assert_eq!(texts(&book, "community.notes"), vec![(1, 400), (3, 50), (2, 100)]);
}

#[test]
fn a_record_bent_on_the_disk_is_left_out_and_said() {
    let good = signed(1, "community.notes", 1, 100);
    let mut bent = signed(2, "community.notes", 2, 100);
    bent[20] ^= 1;
    let mut book = Book::default();
    let why = book.reload(&[&good, b"short", &bent, &good]);
    let expect = [Refused::Length, Refused::Signature].map(NotPut::Refused);
    assert_eq!(why, [&expect[..], &[NotPut::Held]].concat());
    assert_eq!(book.records(), vec![&good[..]]);
}

#[test]
fn the_book_is_written_only_once_the_file_was_read() {
    let mut book = Book::default();
    assert!(book.put(&signed(1, "community.notes", 1, 100), listed).is_ok());
    assert!(!book.loaded(), "a write now would lose the reviews of earlier boots");
    assert!(book.reload(&[]).is_empty());
    assert!(book.loaded());
}
