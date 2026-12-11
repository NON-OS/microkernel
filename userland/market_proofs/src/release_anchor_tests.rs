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

//! The proof anchors OP_GET_RELEASE carries after the escrow fields: what
//! the market writes the client reads back, a reply cut anywhere or long by
//! a byte is refused, and the readers of the fields before them are unmoved.

use alloc::string::String;

use nonos_market_proto::MAX_PROOF_ANCHORS;
use nonos_market_proto::{parse_release, parse_release_escrow, LOCAL_VALIDATOR};

use crate::readiness_tests::fixture::release;
use crate::release_wire::{encode, try_encode};
use crate::store::vouched::vouched;

fn anchored(n: usize) -> nonos_marketplace_abi::CapsuleRelease {
    let mut rel = release("x86_64-linux", 0);
    let ext = rel.ext.as_mut().unwrap();
    ext.proof_anchors = (0..n).map(|i| [0xA0 + i as u8; 32]).collect();
    (ext.chunk_root, ext.content_len) = ([0x5A; 32], 70_000);
    rel.validation.validator_id = String::from(LOCAL_VALIDATOR);
    rel
}

#[test]
fn every_count_of_anchors_reads_back_as_written() {
    assert_eq!(MAX_PROOF_ANCHORS, nonos_marketplace_abi::MAX_PROOF_ANCHORS as usize);
    for n in 0..=MAX_PROOF_ANCHORS {
        let rel = anchored(n);
        let got = parse_release(&encode(&rel)).unwrap();
        assert_eq!(got.proof_anchors, rel.ext.unwrap().proof_anchors, "{n} anchors");
    }
    let mut rel = anchored(0);
    rel.ext = None;
    assert!(parse_release(&encode(&rel)).unwrap().proof_anchors.is_empty(), "no ext");
}

#[test]
fn a_reply_cut_or_long_is_refused_by_both_readers() {
    let body = encode(&anchored(3));
    for n in 0..body.len() {
        assert!(parse_release(&body[..n]).is_none(), "cut at {n}");
        assert!(parse_release_escrow(&body[..n]).is_none(), "escrow, cut at {n}");
    }
    let long = [&body[..], &[0]].concat();
    assert!(parse_release(&long).is_none() && parse_release_escrow(&long).is_none());
}

#[test]
fn more_anchors_than_the_abi_allows_are_neither_written_nor_read() {
    assert!(try_encode(&anchored(MAX_PROOF_ANCHORS + 1)).is_none());
    let mut body = encode(&anchored(MAX_PROOF_ANCHORS));
    let at = body.len() - MAX_PROOF_ANCHORS * 32 - 4;
    body[at..at + 4].copy_from_slice(&(MAX_PROOF_ANCHORS as u32 + 1).to_le_bytes());
    body.extend_from_slice(&[0xEE; 32]);
    assert!(parse_release(&body).is_none() && parse_release_escrow(&body).is_none());
}

#[test]
fn the_fields_before_the_anchors_read_as_before() {
    let body = encode(&anchored(3));
    let e = parse_release_escrow(&body).unwrap();
    assert_eq!((e.chunk_root, e.content_len), ([0x5A; 32], 70_000));
    assert!(vouched(&body), "the validator is read past nothing it does not know");
}
