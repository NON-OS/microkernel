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

//! Real state of mainnet block 26,651,102 read from proofs alone: the NOX
//! proxy account, its ERC-1967 implementation slot holding the implementation
//! the OS pins, a slot it never wrote, and an address with nothing at it.

mod common;

use common::{fixture, hex, nodes, refs, word};
use nonos_eth_proof::{account, storage, Account, EMPTY_ROOT};

fn address(s: &str) -> [u8; 20] {
    hex(s).try_into().unwrap()
}

const NOX_IMPLEMENTATION: &str = "0x961df76e76c4455fb7580a5e0330f03e4c07d409";

#[test]
fn the_nox_proxy_account_is_read_from_the_state_root() {
    let f = fixture();
    let (root, nox) = (word(f["stateRoot"].as_str().unwrap()), &f["nox"]);
    let proof = nodes(&nox["accountProof"]);
    let got = account(&root, &address(nox["address"].as_str().unwrap()), &refs(&proof)).unwrap();
    assert_eq!(got.nonce, 1);
    assert_eq!(got.balance, [0; 32]);
    assert_eq!(got.storage_root, word(nox["storageHash"].as_str().unwrap()));
    assert_eq!(got.code_hash, word(nox["codeHash"].as_str().unwrap()));
}

#[test]
fn the_implementation_slot_holds_the_pinned_implementation() {
    let f = fixture();
    let nox = &f["nox"];
    let root = word(nox["storageHash"].as_str().unwrap());
    let slot = &nox["storageProof"][0];
    let proof = nodes(&slot["proof"]);
    let got = storage(&root, &word(slot["key"].as_str().unwrap()), &refs(&proof)).unwrap();
    assert_eq!(got, word(NOX_IMPLEMENTATION));
}

#[test]
fn a_slot_never_written_is_zero_by_proof() {
    let f = fixture();
    let nox = &f["nox"];
    let root = word(nox["storageHash"].as_str().unwrap());
    let slot = &nox["storageProof"][1];
    assert_eq!(slot["value"], "0x0");
    let proof = nodes(&slot["proof"]);
    assert_eq!(storage(&root, &word(slot["key"].as_str().unwrap()), &refs(&proof)), Ok([0; 32]));
}

#[test]
fn an_address_with_nothing_at_it_is_the_empty_account_by_proof() {
    let f = fixture();
    let (root, absent) = (word(f["stateRoot"].as_str().unwrap()), &f["absent"]);
    let proof = nodes(&absent["accountProof"]);
    let got = account(&root, &address(absent["address"].as_str().unwrap()), &refs(&proof));
    assert_eq!(got, Ok(Account::EMPTY));
    assert_eq!(Account::EMPTY.storage_root, EMPTY_ROOT);
}

#[test]
fn an_empty_storage_root_needs_no_nodes() {
    assert_eq!(storage(&EMPTY_ROOT, &[7; 32], &[]), Ok([0; 32]));
    assert!(storage(&EMPTY_ROOT, &[7; 32], &[&hex("0x80")]).is_err(), "a node past an empty root");
}
