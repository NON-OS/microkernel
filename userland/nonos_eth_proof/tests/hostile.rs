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

//! What a node that lies can send instead of the mainnet proofs: any byte
//! changed, a node dropped, added or reordered, the proof of another key,
//! another root. Each is refused or shows the key absent where it truly
//! is; none ever yields a value the honest proof does not.

mod common;

use common::{fixture, nodes, refs, word};
use nonos_eth_proof::{keccak, storage, verify, ProofError, MAX_NODES};

/// The state root, the NOX account key and its proof.
fn account_case() -> ([u8; 32], [u8; 32], Vec<Vec<u8>>) {
    let f = fixture();
    let addr = common::hex(f["nox"]["address"].as_str().unwrap());
    (word(f["stateRoot"].as_str().unwrap()), keccak(&addr), nodes(&f["nox"]["accountProof"]))
}

#[test]
fn every_single_byte_changed_in_any_node_is_refused() {
    let (root, key, proof) = account_case();
    let honest = verify(&root, &key, &refs(&proof)).unwrap().unwrap().to_vec();
    for n in 0..proof.len() {
        for i in 0..proof[n].len() {
            let mut bad = proof.clone();
            bad[n][i] ^= 0x01;
            match verify(&root, &key, &refs(&bad)) {
                Err(_) => {}
                Ok(v) => panic!("node {n} byte {i}: {:?} instead of {}", v, honest.len()),
            }
        }
    }
}

#[test]
fn a_node_dropped_added_or_swapped_is_refused() {
    let (root, key, proof) = account_case();
    let mut short = proof.clone();
    short.pop();
    assert_eq!(verify(&root, &key, &refs(&short)), Err(ProofError::Length));
    let mut long = proof.clone();
    long.push(proof[0].clone());
    assert_eq!(verify(&root, &key, &refs(&long)), Err(ProofError::Length));
    let mut swapped = proof.clone();
    swapped.swap(1, 2);
    assert_eq!(verify(&root, &key, &refs(&swapped)), Err(ProofError::Hash));
    assert_eq!(verify(&root, &key, &[]), Err(ProofError::Length));
}

#[test]
fn the_proof_of_one_key_never_gives_a_value_for_another() {
    let (root, key, proof) = account_case();
    for k in 0..64u8 {
        let mut other = key;
        other[usize::from(k / 2)] ^= if k.is_multiple_of(2) { 0x10 } else { 0x01 };
        assert!(!matches!(verify(&root, &other, &refs(&proof)), Ok(Some(_))), "nibble {k}");
    }
}

#[test]
fn another_root_is_refused() {
    let (mut root, key, proof) = account_case();
    root[31] ^= 1;
    assert_eq!(verify(&root, &key, &refs(&proof)), Err(ProofError::Hash));
}

#[test]
fn a_proof_longer_than_any_key_is_refused_before_hashing() {
    let (root, key, _) = account_case();
    let many = vec![vec![0xc0u8]; MAX_NODES + 1];
    assert_eq!(verify(&root, &key, &refs(&many)), Err(ProofError::Length));
}

#[test]
fn the_storage_proof_of_the_slot_never_written_cannot_be_read_as_written() {
    let f = fixture();
    let nox = &f["nox"];
    let root = word(nox["storageHash"].as_str().unwrap());
    let (set, unset) = (&nox["storageProof"][0], &nox["storageProof"][1]);
    let set_proof = nodes(&set["proof"]);
    let got = storage(&root, &word(unset["key"].as_str().unwrap()), &refs(&set_proof));
    assert!(matches!(got, Ok(w) if w == [0; 32]) || got.is_err(), "{got:?}");
}
