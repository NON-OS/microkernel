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
//! The proof of the empty trie, as nodes answer it for an account with no
//! storage: no node at all, or the one node 0x80 whose hash is EMPTY_ROOT.
//! Either shows every key absent; nothing more rides with it, and 0x80
//! proves nothing under any other root.

use nonos_eth_proof::{storage, verify, ProofError, EMPTY_ROOT};

const KEY: [u8; 32] = [7; 32];
const EMPTY: &[u8] = &[0x80];

#[test]
fn no_node_under_the_empty_root_is_absent() {
    assert_eq!(verify(&EMPTY_ROOT, &KEY, &[]), Ok(None));
}

#[test]
fn the_empty_string_node_under_the_empty_root_is_absent() {
    assert_eq!(verify(&EMPTY_ROOT, &KEY, &[EMPTY]), Ok(None));
}

#[test]
fn a_slot_of_an_account_with_no_storage_reads_zero() {
    assert_eq!(storage(&EMPTY_ROOT, &[0; 32], &[EMPTY]), Ok([0; 32]));
}

#[test]
fn the_empty_string_node_twice_is_refused() {
    assert!(verify(&EMPTY_ROOT, &KEY, &[EMPTY, EMPTY]).is_err());
}

#[test]
fn the_empty_string_node_under_another_root_is_refused() {
    assert_eq!(verify(&[1; 32], &KEY, &[EMPTY]), Err(ProofError::Hash));
}

#[test]
fn any_other_node_under_the_empty_root_is_refused() {
    assert_eq!(verify(&EMPTY_ROOT, &KEY, &[&[0xc0]]), Err(ProofError::Hash));
}
