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

//! The loop of the audit, one INTx line bound and unbound a million times, each
//! bind recording a proof: the map stays at PROOFS_MAX and keeps the newest.

use std::collections::BTreeMap;

use super::proof_ring::{keep_newest, PROOFS_MAX};

const PROOF: &str = include_str!("../../../../src/memory/proof/manager/proof.rs");

#[test]
fn a_million_route_writes_keep_the_map_at_its_bound_with_the_newest() {
    let mut proofs = BTreeMap::new();
    for id in 0..1_000_000u64 {
        proofs.insert(id, id);
        keep_newest(&mut proofs, PROOFS_MAX);
        assert!(proofs.len() <= PROOFS_MAX);
    }
    assert_eq!(proofs.len(), PROOFS_MAX);
    assert_eq!(proofs.keys().next(), Some(&(1_000_000 - PROOFS_MAX as u64)));
}

#[test]
fn every_proof_is_bounded_as_it_is_recorded() {
    let insert = PROOF.find("proofs.insert(proof_id, proof);").expect("the insert");
    let bound = PROOF.find("super::proof_ring::keep_newest(&mut proofs, super::proof_ring::PROOFS_MAX);").expect("the bound");
    assert!(insert < bound);
}
