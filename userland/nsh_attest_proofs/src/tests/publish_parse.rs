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

//! Row a of step 7 on the publish path: the document parses to its last
//! byte, every length inside its limit, or is refused with the reason.

use nsh_attest::publish::{Publish, MAX_PUB};
use nsh_attest::{Doc, FormatFault, Refusal};

use crate::build::publish::Pub;

fn honest() -> Pub {
    Pub::honest([6; 32], [0xA7; 32])
}

#[test]
fn an_honest_document_parses_field_by_field() {
    let b = honest().bytes();
    let p = Publish::parse(&b).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!((p.head, p.app_key, p.pcr8, p.pcr9), (&[6; 32], &[0xA7; 32], &[8; 32], &[9; 32]));
    assert_eq!(p.ak_public.len(), 64);
}

#[test]
fn every_cut_and_a_trailing_byte_are_refused() {
    let b = honest().bytes();
    for n in 0..b.len() {
        assert!(Publish::parse(&b[..n]).is_err(), "a cut at {n} parsed");
    }
    let mut t = honest();
    t.trailing = vec![0];
    assert_eq!(Publish::parse(&t.bytes()), Err(Refusal::Format(FormatFault::Trailing)));
}

#[test]
fn another_magic_or_version_is_refused_and_neither_parser_reads_the_other() {
    let mut m = honest();
    m.magic = *b"NONOSATT";
    assert_eq!(Publish::parse(&m.bytes()), Err(Refusal::Format(FormatFault::Magic)));
    assert_eq!(Doc::parse(&honest().bytes()), Err(Refusal::Format(FormatFault::Magic)));
    let mut v = honest();
    v.version = 2;
    assert_eq!(Publish::parse(&v.bytes()), Err(Refusal::Version(2)));
}

#[test]
fn a_length_over_its_limit_or_a_short_point_is_refused() {
    let b = honest().bytes();
    let attest_len = 8 + 4 + 4 * 32;
    let mut over = b.clone();
    over[attest_len..attest_len + 4].copy_from_slice(&1025u32.to_be_bytes());
    assert_eq!(Publish::parse(&over), Err(Refusal::Format(FormatFault::Oversize)));
    let mut point = b.clone();
    let at = b.len() - 64 - 4;
    point[at..at + 4].copy_from_slice(&63u32.to_be_bytes());
    assert_eq!(Publish::parse(&point), Err(Refusal::Format(FormatFault::Value)));
    let mut big = b;
    big.resize(MAX_PUB + 1, 0);
    assert_eq!(Publish::parse(&big), Err(Refusal::Format(FormatFault::Oversize)));
}
