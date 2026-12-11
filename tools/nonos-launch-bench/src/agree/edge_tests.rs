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

//! The ed25519_edge group through the kernel signature dispatch and the
//! nonos-sign one: the verdict of the rule of NKA-2026-169 from both, on
//! every vector.

use nonos_capsule_sign::algs::AlgId as SignAlg;
use nonos_capsule_sign::sign::verify_with;

use crate::crypto::asymmetric::alg_id::{verify, AlgId};

use super::vectors;

#[test]
fn both_verifiers_give_each_edge_vector_the_verdict_of_the_rule() {
    let all = vectors::edge();
    assert_eq!(all.len(), 33, "edge vectors read");
    for v in &all {
        let kernel = verify(AlgId::Ed25519, &v.key, &v.message, &v.signature).unwrap_or(false);
        let sign = verify_with(SignAlg::Ed25519, &v.key, &v.message, &v.signature).unwrap_or(false);
        assert_eq!(kernel, sign, "{}", v.name);
        assert_eq!(kernel, v.expect, "{}", v.name);
    }
}
