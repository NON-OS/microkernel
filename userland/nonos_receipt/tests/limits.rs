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
//! Every length past its limit is refused by the writer and the reader
//! alike, so nothing written is ever refused when read back.

mod common;

use common::{body, receipt, with_body};
use nonos_receipt::*;

fn too_long(link: Link, field: &'static str) -> Error {
    Error::TooLong { at: Place::Link(link), field }
}

#[test]
fn the_writer_refuses_each_field_past_its_limit() {
    let mut r = receipt();
    r.build.target = "a".repeat(MAX_TEXT + 1);
    assert_eq!(r.encode(), Err(too_long(Link::Build, "target")));
    let mut r = receipt();
    r.admission.cert = vec![0; MAX_CERT + 1];
    assert_eq!(r.encode(), Err(too_long(Link::Admission, "cert")));
    let mut r = receipt();
    r.build.inferences = vec![[0; 32]; MAX_INFERENCES + 1];
    assert_eq!(r.encode(), Err(too_long(Link::Build, "inference_count")));
    let mut r = receipt();
    r.results.outcomes = vec![common::outcome("t", Verdict::Pass); MAX_SEALS + 1];
    assert_eq!(r.encode(), Err(too_long(Link::Results, "count")));
    let mut r = receipt();
    r.quote.document = vec![0; MAX_BODY + 1];
    assert_eq!(r.encode(), Err(Error::BodyTooLong(Link::Quote)));
    r.quote.document.pop();
    assert!(r.encode().is_ok(), "a body of exactly 1 MiB");
}

#[test]
fn the_reader_refuses_each_field_past_its_limit() {
    let refused = |link, b: &[u8]| Receipt::decode(&with_body(link, b)).unwrap_err();
    let mut b = body(Link::Build);
    b[64..66].copy_from_slice(&(MAX_TEXT as u16 + 1).to_le_bytes());
    assert_eq!(refused(Link::Build, &b), too_long(Link::Build, "target"));
    let mut b = body(Link::Admission);
    b[65..67].copy_from_slice(&(MAX_CERT as u16 + 1).to_le_bytes());
    assert_eq!(refused(Link::Admission, &b), too_long(Link::Admission, "cert"));
    let mut b = body(Link::Results);
    b[96..98].copy_from_slice(&(MAX_SEALS as u16 + 1).to_le_bytes());
    assert_eq!(refused(Link::Results, &b), too_long(Link::Results, "count"));
    let mut b = body(Link::Build);
    let at = 64 + 2 + "x86_64-nonos-user".len() + 66;
    b[at..at + 2].copy_from_slice(&(MAX_INFERENCES as u16 + 1).to_le_bytes());
    assert_eq!(refused(Link::Build, &b), too_long(Link::Build, "inference_count"));
}

#[test]
fn a_head_naming_a_body_past_1_mib_is_refused_before_it_is_read() {
    let mut b = common::bytes();
    let (head, _) = common::at(&b, Link::Quote);
    b[head + 4..head + 8].copy_from_slice(&(MAX_BODY as u32 + 1).to_le_bytes());
    assert_eq!(Receipt::decode(&b), Err(Error::BodyTooLong(Link::Quote)));
}
