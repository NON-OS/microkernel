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

//! A flood of reviews pushes the first to arrive out and never closes the
//! pool: per listing and in all, the last to arrive is always kept.

use super::fixture::{by, listed, signed};
use crate::reviews_book::{Book, PER_LISTING, TOTAL};

#[test]
fn a_listing_flooded_keeps_its_latest_share() {
    let mut book = Book::default();
    for n in 0..PER_LISTING + 3 {
        assert!(book.put(&by(n, "community.notes"), listed).is_ok(), "never full: {n}");
    }
    let kept = book.of(b"community.notes");
    assert_eq!(kept.len(), PER_LISTING);
    assert_eq!(kept.first().map(|k| k.review.written_at), Some(PER_LISTING as u64 + 3));
    assert_eq!(kept.last().map(|k| k.review.written_at), Some(4), "the first three went");
    assert!(book.put(&signed(1, "community.other", 0, 9), listed).is_ok(), "others still fit");
}

#[test]
fn a_flood_of_every_listing_keeps_the_total_and_the_latest() {
    let mut book = Book::default();
    let honest = signed(1, "community.honest", 1, 5);
    assert!(book.put(&honest, listed).is_ok());
    for n in 0..TOTAL {
        let listing = format!("community.l{}", n % 40);
        assert!(book.put(&by(n, &listing), listed).is_ok(), "never full: {n}");
    }
    assert_eq!(book.records().len(), TOTAL);
    assert!(book.of(b"community.honest").is_empty(), "the first to arrive went first");
    let again = signed(1, "community.honest", 1, 6);
    assert!(book.put(&again, listed).is_ok(), "the pool is never closed");
    assert_eq!(book.records().len(), TOTAL);
}
