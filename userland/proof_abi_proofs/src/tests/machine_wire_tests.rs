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

//! The MACHINE op: a body of the nonce alone; its scope the nonce of the
//! verifier alone and in a domain no other scope shares; its context the
//! nonce alone in a domain of its own; its stages
//! numbered past the ones a PROVE reports.

use nonos_proof_abi::wire::{MachineRequest, Stage, MACHINE, MACHINE_BODY};
use nonos_proof_abi::{delivery_scope, machine_ctx, machine_scope, market_scope};

#[test]
fn the_body_is_the_nonce_and_nothing_else() {
    assert_eq!((MACHINE, MACHINE_BODY), (8, 32));
    let n = [0x5a; 32];
    let b = MachineRequest { nonce: &n }.encode();
    assert_eq!(MachineRequest::decode(&b).map(|r| *r.nonce), Some(n));
    assert!(MachineRequest::decode(&b[..31]).is_none(), "short");
    assert!(MachineRequest::decode(&[&b[..], &[0]].concat()).is_none(), "long");
}

#[test]
fn the_scope_is_the_nonce_alone_in_its_own_domain() {
    let (a, b) = ([1u8; 32], [2u8; 32]);
    let w = nox_verify::attest::digest_words(
        blake3::hash(&[&b"NONOS-MACHINE-SCOPE-v1"[..], &a[..]].concat()).as_bytes(),
    );
    assert_eq!(machine_scope(&a), [w[0], w[1]]);
    assert_ne!(machine_scope(&a), machine_scope(&b), "two nonces, two scopes");
    assert_ne!(machine_scope(&a), market_scope(&a, 0), "not a market scope");
    assert_ne!(machine_scope(&a), delivery_scope(&a, 0), "not a delivery scope");
}

#[test]
fn the_context_is_the_nonce_alone_in_a_domain_of_its_own() {
    let n = [7u8; 32];
    let w = nox_verify::attest::digest_words(
        blake3::hash(&[&b"NONOS-MACHINE-CTX-v1"[..], &n[..]].concat()).as_bytes(),
    );
    assert_eq!(machine_ctx(&n), w);
    assert_ne!(machine_ctx(&n), machine_ctx(&[8; 32]), "another nonce");
    assert_ne!(machine_ctx(&n)[..2], machine_scope(&n)[..], "not the scope");
}

#[test]
fn each_stage_reads_back_at_its_own_code_and_none_past_them() {
    for v in 0..10u8 {
        assert_eq!(Stage::from_u8(v).map(|s| s as u8), Some(v));
    }
    assert_eq!(Stage::from_u8(10), None);
    assert_eq!((Stage::Registry as u8, Stage::Verify as u8), (6, 9));
}
