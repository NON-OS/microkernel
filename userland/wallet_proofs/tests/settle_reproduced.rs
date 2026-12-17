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

//! Settle answers `reproduced` from the proven claim and the time of the
//! block it anchors, as the release registry computes it. The claim slots
//! are the ones an EVM wrote a claim to (claim id 0x11 repeated), the block
//! time the one a hashed mainnet header holds, and a word no claim could
//! hold is refused rather than read as no.

extern crate alloc;

#[path = "../../capsule_nox_settle/src/chain/header_check.rs"]
mod header_check;
#[path = "../../capsule_nox_settle/src/chain/reproduced.rs"]
mod reproduced;

use nonos_settle_proto::EPROTO;
use reproduced::{claim_id, claim_slots, reproduced};

const BLOCK: &str = include_str!("settle_proven/block_26651102.json");
const NOW: u64 = 1_800_000_000;

fn word(v: u64) -> [u8; 32] {
    let mut w = [0u8; 32];
    w[24..].copy_from_slice(&v.to_be_bytes());
    w
}

fn hex(s: &str) -> [u8; 32] {
    let mut w = [0u8; 32];
    for (i, b) in w.iter_mut().enumerate() {
        *b = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).unwrap();
    }
    w
}

/// The four words of a claim: state, attesters, counted, window end.
fn says(state: u64, attesters: u64, counted: u64, window_end: u64) -> bool {
    let words = [word(state), word(attesters), word(counted), word(window_end)];
    reproduced(&words, NOW).unwrap() == word(1)
}

#[test]
fn the_block_time_is_read_from_the_hashed_header() {
    let result = &BLOCK.trim_end()[BLOCK.find("\"result\":").unwrap() + 9..];
    let block = result.strip_suffix('}').unwrap().as_bytes();
    assert_eq!(header_check::header_root(block, 26_651_102).unwrap().timestamp, 0x6b24_0657);
}

#[test]
fn the_claim_slots_are_those_an_evm_wrote() {
    let base = "3457405ce2152b6317347888618027bd5912e3026e48a5654384dbcb99a45b6e";
    let at = |n: u8| {
        let mut s = hex(base);
        s[31] += n;
        s
    };
    let window = hex("f3308d64dd30200a981fbb01272a1f05b4cfb7ca1b636aed03d9bc7474b03f9e");
    assert_eq!(claim_slots(&[0x11; 32]), vec![at(2), at(7), at(17), window]);
    let cid = hex("6c0a350186572c0fecdf179593b3bbca67e95ae0493006816d524b670cebaf6c");
    assert_eq!(claim_id(&[0xa1; 32], &[0xd1; 32]), cid);
}

#[test]
fn an_upheld_claim_counts_and_a_refuted_or_unclaimed_one_does_not() {
    assert!(says(4, 0, 0, 0));
    assert!(!says(3, 9, 1, 0), "refuted");
    assert!(!says(0, 0, 0, 0), "no claim");
}

#[test]
fn a_challenged_claim_counts_only_if_it_counted_before() {
    assert!(says(2, 3, 1, NOW + 1));
    assert!(!says(2, 9, 0, 0));
}

#[test]
fn an_open_claim_counts_with_quorum_once_its_window_ended() {
    assert!(says(1, 3, 0, NOW));
    assert!(!says(1, 3, 0, NOW + 1), "window open");
    assert!(!says(1, 2, 0, 0), "below quorum");
}

#[test]
fn a_word_no_claim_could_hold_is_refused() {
    let mut high = word(4);
    high[0] = 1;
    for words in [
        vec![word(256), word(0), word(0), word(0)],
        vec![word(1), word(10), word(0), word(0)],
        vec![word(2), word(3), word(2), word(0)],
        vec![high, word(0), word(0), word(0)],
        vec![word(4), word(0), word(0)],
    ] {
        assert_eq!(reproduced(&words, NOW), Err(EPROTO));
    }
}
