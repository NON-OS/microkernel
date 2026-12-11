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
//! Every refusal of abi/receipt_chain.md §2, each with its own error.

mod common;

use common::{at, body, bytes, with_body};
use nonos_receipt::*;

fn refused(b: &[u8]) -> Error {
    Receipt::decode(b).unwrap_err()
}

#[test]
fn a_version_magic_or_count_it_does_not_know() {
    let mut b = bytes();
    b[8] = 2;
    assert_eq!(refused(&b), Error::Version(2));
    let mut b = bytes();
    b[0] = b'X';
    assert_eq!(refused(&b), Error::Magic);
    let mut b = bytes();
    b[10] = 8;
    assert_eq!(refused(&b), Error::LinkCount(8));
}

#[test]
fn a_link_out_of_order_missing_or_repeated() {
    let b = bytes();
    let (src, _) = at(&b, Link::Source);
    let (bld, _) = at(&b, Link::Build);
    let (prf, _) = at(&b, Link::Proofs);
    let swapped = [&b[..src], &b[bld..prf], &b[src..bld], &b[prf..]].concat();
    assert_eq!(refused(&swapped), Error::Order { expected: Link::Source, found: 3 });
    let missing = [&b[..src], &b[bld..]].concat();
    assert_eq!(refused(&missing), Error::Order { expected: Link::Source, found: 3 });
    let repeated = [&b[..bld], &b[src..bld], &b[bld..]].concat();
    assert_eq!(refused(&repeated), Error::Order { expected: Link::Build, found: 2 });
}

#[test]
fn a_reserved_field_that_is_not_zero() {
    let mut b = bytes();
    b[12] = 1;
    assert_eq!(refused(&b), Error::Reserved(Place::Header));
    for link in LINKS {
        let mut b = bytes();
        let head = at(&b, link).0;
        b[head + 2] = 1;
        assert_eq!(refused(&b), Error::Reserved(Place::Link(link)), "{link:?}");
    }
}

#[test]
fn a_body_with_bytes_left_over_or_cut_short() {
    for link in
        [Link::Tests, Link::Source, Link::Build, Link::Proofs, Link::Admission, Link::Results]
    {
        let mut long = body(link);
        long.push(0);
        assert_eq!(
            refused(&with_body(link, &long)),
            Error::Leftover(Place::Link(link)),
            "{link:?}"
        );
        let short = body(link);
        let cut = refused(&with_body(link, &short[..short.len() - 1]));
        assert!(
            matches!(cut, Error::CutShort { at: Place::Link(l), .. } if l == link),
            "{link:?}: {cut:?}"
        );
    }
    let b = bytes();
    assert!(matches!(
        refused(&b[..b.len() - 1]),
        Error::CutShort { at: Place::Link(Link::Quote), .. }
    ));
    assert!(matches!(refused(&b[..10]), Error::CutShort { at: Place::Header, .. }));
}

#[test]
fn bytes_after_link_7_are_not_a_receipt() {
    let mut b = bytes();
    b.push(0);
    assert_eq!(refused(&b), Error::Trailing);
}

#[test]
fn a_closed_value_outside_its_set() {
    let closed = |link, offset: usize, value: u8, field| {
        let mut b = body(link);
        b[offset] = value;
        let got = refused(&with_body(link, &b));
        assert_eq!(got, Error::Closed { at: Place::Link(link), field, value }, "{field}");
    };
    closed(Link::Tests, 0, 2, "origin");
    closed(Link::Source, 32, 3, "vcs");
    let target = 2 + "x86_64-nonos-user".len();
    closed(Link::Build, 64 + target + 64, 3, "author");
    closed(Link::Build, 64 + target + 65, 2, "reproducible");
    let first_result = 32 + 32 + 16 + 8 + 8 + 2 + 2 + "tests/a.rs".len();
    closed(Link::Results, first_result, 3, "result");
}

#[test]
fn a_commit_whose_length_its_vcs_does_not_fix() {
    let mut b = body(Link::Source);
    b[32] = 2;
    assert_eq!(refused(&with_body(Link::Source, &b)), Error::CommitLength(20));
}

#[test]
fn a_text_field_that_is_not_utf8() {
    let mut b = body(Link::Build);
    b[64 + 2] = 0xff;
    let got = refused(&with_body(Link::Build, &b));
    assert_eq!(got, Error::Utf8 { at: Place::Link(Link::Build), field: "target" });
}
