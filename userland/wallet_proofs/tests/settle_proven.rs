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

//! Settle believes a block only when its header hashes to the hash named, and
//! a storage word only when its proof walks from the state root of that
//! header. Shown on mainnet block 26,651,102 as a public node answered: the
//! implementation slot of the NOX proxy reads as the pinned implementation,
//! and a header or proof changed anywhere is refused, never read as zero.

extern crate alloc;

#[path = "../../capsule_nox_settle/src/chain/header_check.rs"]
mod header_check;
#[path = "../../capsule_nox_settle/src/chain/proof_check.rs"]
mod proof_check;

use header_check::{header_root, Header};
use nonos_settle_proto::EPROTO;
use proof_check::{order_view, proven_words, result_object};

const BLOCK: &str = include_str!("settle_proven/block_26651102.json");
const PROOF: &str = include_str!("settle_proven/proof_nox_26651102.json");
const NUMBER: u64 = 26_651_102;
const NOX: &str = "0a26c80be4e060e688d7c23addb92cbb5d2c9eca";
const IMPLEMENTATION_SLOT: &str =
    "360894a13ba1a3210667c828492db98dca3e2076cc3735a920a3ca505d382bbc";

fn nox() -> [u8; 20] {
    word(NOX)[12..].try_into().unwrap()
}

const fn nib(c: u8) -> u8 {
    if c >= b'a' {
        c - b'a' + 10
    } else {
        c - b'0'
    }
}

fn word(s: &str) -> [u8; 32] {
    let mut out = [0u8; 32];
    let s = s.trim_start_matches("0x");
    let pad = 64 - s.len();
    for (i, c) in s.bytes().enumerate() {
        let at = pad + i;
        out[at / 2] |= nib(c) << if at.is_multiple_of(2) { 4 } else { 0 };
    }
    out
}

fn block() -> &'static [u8] {
    result_object(BLOCK.as_bytes()).unwrap()
}

fn slots() -> [[u8; 32]; 2] {
    [word(IMPLEMENTATION_SLOT), word("ff")]
}

#[test]
fn the_header_hashes_to_its_block_and_gives_the_state_root() {
    let Header { hash, state_root: root, .. } = header_root(block(), NUMBER).unwrap();
    assert_eq!(hash, word("70bdcbdf7328adecd81110f0016c31b159475b37d16ef089f1664ad0645f24f1"));
    assert_eq!(root, word("321fdfcfa4d7117d0158f4554b4514142cef0d772f8652ea517a9e8d4fe8e5df"));
}

#[test]
fn a_header_of_another_number_or_changed_is_refused() {
    assert_eq!(header_root(block(), NUMBER + 1), Err(EPROTO));
    let changed = BLOCK.replacen("\"gasUsed\":\"0x", "\"gasUsed\":\"0x1", 1);
    assert_eq!(header_root(result_object(changed.as_bytes()).unwrap(), NUMBER), Err(EPROTO));
}

#[test]
fn the_implementation_slot_is_proven_from_the_header() {
    let root = header_root(block(), NUMBER).unwrap().state_root;
    let (code, words) = proven_words(PROOF.as_bytes(), &root, &nox(), &slots()).unwrap();
    assert_eq!(words, vec![word("961df76e76c4455fb7580a5e0330f03e4c07d409"), [0; 32]]);
    assert_eq!(code, word("864cc9ad53b338b82da1f7cab85ab0b3d5c8861acb422b6fec63cf36234f36a6"));
}

#[test]
fn a_proof_against_another_root_or_for_another_slot_is_refused() {
    let mut root = header_root(block(), NUMBER).unwrap().state_root;
    let [implementation, unset] = slots();
    assert_eq!(
        proven_words(PROOF.as_bytes(), &root, &nox(), &[unset, implementation]),
        Err(EPROTO)
    );
    root[0] ^= 1;
    assert_eq!(proven_words(PROOF.as_bytes(), &root, &nox(), &slots()), Err(EPROTO));
}

#[test]
fn a_changed_node_is_refused_never_read_as_zero() {
    let root = header_root(block(), NUMBER).unwrap().state_root;
    let at = PROOF.find("\"proof\":[\"0x").unwrap() + 20;
    let flipped = if &PROOF[at..at + 1] == "a" { "b" } else { "a" };
    let changed = format!("{}{}{}", &PROOF[..at], flipped, &PROOF[at + 1..]);
    assert_eq!(proven_words(changed.as_bytes(), &root, &nox(), &slots()), Err(EPROTO));
}

#[test]
fn the_proof_of_one_address_is_refused_for_another() {
    let root = header_root(block(), NUMBER).unwrap().state_root;
    assert_eq!(proven_words(PROOF.as_bytes(), &root, &[0; 20], &slots()), Err(EPROTO));
}

#[test]
fn order_of_puts_the_amount_second_and_extra_zero() {
    let read = [[1; 32], [2; 32], [3; 32], [4; 32]];
    assert_eq!(order_view(&read), [[1; 32], [4; 32], [0; 32], [2; 32], [3; 32]]);
}
