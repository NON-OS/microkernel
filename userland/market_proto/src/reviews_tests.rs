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

//! The reviews answer reads back as written, and only as written: a cut, a
//! pad or a count that does not match its records is no answer.

use alloc::vec;
use alloc::vec::Vec;

use super::{parse_reviews, reviews_body};

fn three() -> Vec<u8> {
    reviews_body(&[b"first", b"", &[7u8; 300]]).unwrap_or_default()
}

#[test]
fn an_answer_reads_back_as_written() {
    let body = three();
    let got = parse_reviews(&body).unwrap_or_default();
    assert_eq!(got, vec![&b"first"[..], &b""[..], &[7u8; 300][..]]);
    assert_eq!(parse_reviews(&[0, 0]), Some(Vec::new()), "no review kept");
}

#[test]
fn every_cut_and_a_pad_is_no_answer() {
    let body = three();
    for n in 0..body.len() {
        assert_eq!(body.get(..n).and_then(parse_reviews), None, "cut at {n}");
    }
    let mut padded = body.clone();
    padded.push(0);
    assert_eq!(parse_reviews(&padded), None);
}

#[test]
fn a_count_past_its_records_is_no_answer() {
    let counted = |n: u8| {
        let mut body = three();
        if let Some(c) = body.first_mut() {
            *c = n;
        }
        parse_reviews(&body).map(|r| r.len())
    };
    assert_eq!(counted(4), None);
    assert_eq!(counted(2), None, "a count short of its records leaves bytes over");
}

#[test]
fn a_record_past_a_length_is_not_written() {
    let big = vec![0u8; 70_000];
    assert_eq!(reviews_body(&[&big]), None);
}
