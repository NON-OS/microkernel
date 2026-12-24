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

//! The kernel gate as a release runs it, with no development feature: the
//! root it is held to, the epoch its path is enrolled under, and the code
//! of the verifier refusal it passes on.

use nonos_attest_path::{
    boot_context, digest_to_bytes, encode_v4, leaf, pad_leaf, root_words, Kind, Poseidon, Tree,
};
use nox_verify::attest::words;
use nox_verify::gate::Refusal;

use crate::gate::slot::verify_slot;
use crate::gate::{kernel_membership, BootError, BOOT_EPOCH, DEPTH};

const PROOF8: &[u8] = include_bytes!("fixture/attest8_kernel.bin");

/// A root with the kernel of `measurement` enrolled at slot 0 under `epoch`,
/// and its v4 trailer carrying `proof`.
fn enrolled(measurement: &[u8; 32], epoch: u64, proof: &[u8]) -> ([u8; 32], Vec<u8>) {
    let h = Poseidon::new();
    let mut leaves: Vec<_> = (0..1u32 << DEPTH).map(|i| pad_leaf(&h, &[5; 32], i)).collect();
    leaves[0] = leaf(&h, Kind::Kernel, &boot_context(measurement, epoch)).unwrap();
    let tree = Tree::commit(&h, &leaves, DEPTH).unwrap();
    let trailer = encode_v4(Kind::Kernel, &tree.trailer(0).unwrap(), proof).unwrap();
    (digest_to_bytes(&tree.root().unwrap()), trailer)
}

#[test]
fn a_zero_root_is_refused_as_the_root() {
    let m = [0x21; 32];
    let (_, trailer) = enrolled(&m, BOOT_EPOCH, PROOF8);
    assert_eq!(kernel_membership(&[0; 32], &m, &trailer), Err(BootError::Root));
}

#[test]
fn a_path_enrolled_at_the_boot_epoch_reaches_the_proof_and_another_does_not() {
    let m = [0x22; 32];
    // The path holds, so the proof of another statement is what refuses it.
    let (root, trailer) = enrolled(&m, BOOT_EPOCH, PROOF8);
    assert!(matches!(kernel_membership(&root, &m, &trailer), Err(BootError::Proof(_))));
    for epoch in [0, BOOT_EPOCH + 1] {
        let (root, trailer) = enrolled(&m, epoch, PROOF8);
        assert_eq!(kernel_membership(&root, &m, &trailer), Err(BootError::Path), "epoch {epoch}");
    }
}

#[test]
fn a_format_7_refusal_keeps_the_code_of_its_verifier() {
    let m = [0x23; 32];
    let mut seven = b"NOXP\x07".to_vec();
    seven.extend_from_slice(&[0; 64]);
    let (root, trailer) = enrolled(&m, BOOT_EPOCH, &seven);
    let publics =
        words(root_words(&root).unwrap(), &boot_context(&m, BOOT_EPOCH), Kind::Kernel as u64)
            .unwrap();
    let Err(Refusal::Seven(r)) = verify_slot(&seven, &publics) else {
        panic!("a format 7 header goes to the format 7 verifier");
    };
    assert_ne!(r.code(), 7, "a refusal other than the proof itself, to tell the codes apart");
    assert_eq!(kernel_membership(&root, &m, &trailer), Err(BootError::Proof(r.code())));
}
