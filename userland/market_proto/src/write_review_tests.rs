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

//! The answer that marks the reviews written here, and the body of a review
//! to write: each reads back as written, and a cut or a lie is no answer.

use alloc::vec::Vec;

use super::{parse_reviews_answer, parse_write_review, reviews_answer, write_review_body};

#[test]
fn the_answer_says_which_reviews_were_written_here() {
    let (a, b, c): (&[u8], &[u8], &[u8]) = (b"mine", b"theirs", b"also theirs");
    let body = reviews_answer(&[a], &[b, c]).unwrap_or_default();
    assert_eq!(parse_reviews_answer(&body), Some((1, Vec::from([a, b, c]))));
    let none = reviews_answer(&[], &[]).unwrap_or_default();
    assert_eq!(parse_reviews_answer(&none), Some((0, Vec::new())));
    for n in 0..body.len() {
        assert_eq!(parse_reviews_answer(body.get(..n).unwrap_or_default()), None, "cut at {n}");
    }
}

#[test]
fn an_answer_claiming_more_of_its_own_than_it_holds_is_none() {
    let mut body = reviews_answer(&[b"mine"], &[]).unwrap_or_default();
    if let Some(mine) = body.first_mut() {
        *mine = 2;
    }
    assert_eq!(parse_reviews_answer(&body), None);
}

#[test]
fn a_review_to_write_reads_back_as_written() {
    let body = write_review_body(b"community.notes", 4, "Fine.\nFast.".as_bytes());
    let body = body.unwrap_or_default();
    assert_eq!(parse_write_review(&body), Some((&b"community.notes"[..], 4, &b"Fine.\nFast."[..])));
    let empty = write_review_body(b"community.notes", 5, b"").unwrap_or_default();
    assert_eq!(parse_write_review(&empty), Some((&b"community.notes"[..], 5, &b""[..])));
    let listing_end = 4 + b"community.notes".len();
    for n in 0..=listing_end {
        assert_eq!(parse_write_review(body.get(..n).unwrap_or_default()), None, "cut at {n}");
    }
}
