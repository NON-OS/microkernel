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

//! The statement hashes against the gates' own.

use nonos_attest_path::{
    context_digest, digest_to_bytes, leaf_at, leaf_of, Kind, Poseidon as GateHasher,
};

use super::fixture::fixture;
use crate::domain::{KIND_BOOTLOADER, KIND_KERNEL};
use crate::native::{leaf, scope, words_of};

/// The first compression of the circuit is the v5 leaf of the gate, for both
/// kinds and at every slot tried, so the proof opens the very trees the gates
/// check: `[NONOSLV3, digest, kind, slot + 1, 0]`.
#[test]
fn the_first_compression_is_the_gates_leaf() {
    let h = GateHasher::new();
    let ctx = [0xa5u8; 96];
    let d = context_digest(&ctx).expect("a context digest");
    for (k, kind) in [(KIND_KERNEL, Kind::Kernel), (KIND_BOOTLOADER, Kind::Bootloader)] {
        for slot in [0u8, 1, 5, 255] {
            let gate = digest_to_bytes(&leaf_at(&h, kind, &ctx, slot).expect("a v5 leaf"));
            assert_eq!(leaf(k, &d, slot), words_of(&gate), "slot {slot}");
        }
        // The slot-free leaf of v1 is the leaf of no slot.
        let v1 = digest_to_bytes(&leaf_of(&h, kind, &d));
        assert!((0..=u8::MAX).all(|s| leaf(k, &d, s) != words_of(&v1)));
    }
}

#[test]
fn the_fixture_satisfies_its_statement() {
    let f = fixture();
    assert!(crate::prove::check_for_test(&f.st, &f.w).is_ok());
}

/// Two verifiers, or two windows of one verifier, see unrelated scopes.
#[test]
fn scopes_are_per_verifier_and_per_window() {
    let a = scope(b"faucet", 1).expect("a");
    assert_ne!(a, scope(b"faucet", 2).expect("b"));
    assert_ne!(a, scope(b"relayer", 1).expect("c"));
    assert_ne!(scope(b"ab", 1), scope(b"a", u64::from_le_bytes(*b"b\0\0\0\0\0\0\0")));
}

#[test]
fn an_enrolment_path_with_unequal_lengths_is_refused() {
    let mut f = fixture();
    f.w.bootloader.path.right.push(false);
    assert_eq!(f.w.bootloader.path.slot(), None);
    assert_eq!(crate::prove::check_for_test(&f.st, &f.w), Err(crate::Error::Shape));
}

#[test]
fn an_enrolment_path_beyond_eight_levels_is_refused() {
    let mut f = fixture();
    f.w.kernel.path.siblings.push([stark_proofs::crypto::stark::field::Fp::ZERO; 4]);
    f.w.kernel.path.right.push(false);
    assert_eq!(f.w.kernel.path.slot(), None);
    assert_eq!(crate::prove::check_for_test(&f.st, &f.w), Err(crate::Error::Shape));
}
