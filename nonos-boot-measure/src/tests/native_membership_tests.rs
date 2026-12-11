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

//! Native membership for the shared kernel and bootloader readers.

use nonos_attest_path::{boot_context, digest_to_bytes, encode_v5, leaf_at, pad_leaf};
use nonos_attest_path::{Kind, Poseidon, Tree};

use super::gate_build::{booted, measurement};
#[cfg(feature = "dev-attest")]
use super::gate_build::{root as legacy_root, TRAILER as LEGACY_TRAILER};
use super::record_build::{record, verifier};
#[cfg(feature = "dev-attest")]
use crate::gate::membership;
use crate::gate::{kernel_membership, measured, BootError, BOOT_EPOCH, DEPTH};

fn enrolled(kind: Kind, measurement: &[u8; 32], slot: u8) -> ([u8; 32], Vec<u8>) {
    let h = Poseidon::new();
    let mut leaves: Vec<_> = (0..1u32 << DEPTH).map(|i| pad_leaf(&h, &[4; 32], i)).collect();
    let context = boot_context(measurement, BOOT_EPOCH);
    leaves[usize::from(slot)] = leaf_at(&h, kind, &context, slot).expect("enrolled leaf");
    let tree = Tree::commit(&h, &leaves, DEPTH).expect("enrolled tree");
    (digest_to_bytes(&tree.root().expect("root")), encode_v5(&tree, slot).expect("native path"))
}

#[cfg(feature = "dev-attest")]
#[test]
fn the_measured_loader_is_admitted_under_its_signed_native_root() {
    let measurement = measurement();
    let (root, path) = enrolled(Kind::Bootloader, &measurement, 5);
    let (log, pcr) = booted(&[]);
    let a = measured(&log, &pcr, 5, &record(root, 5), &path, verifier).expect("admitted");
    assert_eq!((a.measurement, a.root, a.epoch), (measurement, root, 5));
}

#[cfg(feature = "dev-attest")]
#[test]
fn the_kernel_is_admitted_only_for_its_enrolled_measurement_and_kind() {
    let digest = [8; 32];
    let (root, path) = enrolled(Kind::Kernel, &digest, 255);
    assert_eq!(kernel_membership(&root, &digest, &path), Ok(()));
    assert_eq!(kernel_membership(&root, &[9; 32], &path), Err(BootError::Path));
    assert_eq!(kernel_membership(&[0; 32], &digest, &path), Err(BootError::Root));
    assert_eq!(membership(&root, &digest, &path), Err(BootError::Path));
}

#[cfg(feature = "dev-attest")]
#[test]
fn legacy_and_native_trailers_do_not_open_each_other_root() {
    let digest = measurement();
    let (root, path) = enrolled(Kind::Bootloader, &digest, 5);
    assert_eq!(membership(&legacy_root(), &digest, LEGACY_TRAILER), Ok(()));
    assert_eq!(membership(&legacy_root(), &digest, &path), Err(BootError::Path));
    assert_eq!(membership(&root, &digest, LEGACY_TRAILER), Err(BootError::Path));
}

#[cfg(feature = "dev-attest")]
#[test]
fn a_native_path_has_one_slot_and_no_trailing_bytes() {
    let digest = [8; 32];
    let (root, mut path) = enrolled(Kind::Kernel, &digest, 5);
    path.push(0);
    assert_eq!(kernel_membership(&root, &digest, &path), Err(BootError::Path));
    path.pop();
    *path.last_mut().expect("slot") = 6;
    assert_eq!(kernel_membership(&root, &digest, &path), Err(BootError::Path));
}

#[cfg(not(feature = "dev-attest"))]
#[test]
fn the_release_requires_a_proof_for_native_boot_paths() {
    let digest = measurement();
    let (boot_root, boot_path) = enrolled(Kind::Bootloader, &digest, 5);
    let (log, pcr) = booted(&[]);
    let record = record(boot_root, 5);
    assert_eq!(
        measured(&log, &pcr, 5, &record, &boot_path, verifier),
        Err(BootError::ProofRequired)
    );
    let (kernel_root, kernel_path) = enrolled(Kind::Kernel, &digest, 5);
    assert_eq!(
        kernel_membership(&kernel_root, &digest, &kernel_path),
        Err(BootError::ProofRequired)
    );
}
