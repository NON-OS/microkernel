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

//! The NOX profile FRI proof, and the leaf that commits a fold pair. Each
//! the leaf of layer `i` holds both values the fold combines, `a = L[i]` and
//! `b = L[i + half]`, so a query opens one path per layer, not two.

use crate::field::Fp4;
use crate::hash::keccak256;
use alloc::vec::Vec;

const DOM_PAIR: &[u8] = b"NONOS-NOX-FRI-PAIR";

/// One layer opened at one query: the fold pair and its path.
#[derive(Clone, Debug, PartialEq)]
pub struct PairOpening {
    pub a: Fp4,
    pub b: Fp4,
    pub path: Vec<[u8; 32]>,
}

/// One query through every layer.
#[derive(Clone, Debug, PartialEq)]
pub struct NoxFriQuery {
    pub layers: Vec<PairOpening>,
}

/// A NOX FRI proof. Its query positions are not in it: the verifier draws
/// them from the shared transcript after the proof-of-work.
#[derive(Clone, Debug, PartialEq)]
pub struct NoxFriProof {
    pub roots: Vec<[u8; 32]>,
    pub final_layer: Vec<Fp4>,
    pub pow_nonce: u64,
    pub queries: Vec<NoxFriQuery>,
}

/// The leaf digest of a fold pair, under its own domain.
pub fn pair_leaf(a: Fp4, b: Fp4) -> [u8; 32] {
    let mut buf = Vec::with_capacity(DOM_PAIR.len() + 64);
    buf.extend_from_slice(DOM_PAIR);
    for c in a.coords().iter().chain(b.coords().iter()) {
        buf.extend_from_slice(&c.value().to_le_bytes());
    }
    keccak256(&buf)
}
