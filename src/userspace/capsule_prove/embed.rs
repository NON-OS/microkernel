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

//! The prover window capsule baked ELF, ID cert, signed manifest and
//! attestation trailer (`PROVE_*`), empty without `nonos-capsule-prove`; an
//! empty built-in image fails the build.

#[cfg(feature = "nonos-capsule-prove")]
pub(super) const PROVE_ELF: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_elf!("../../../userland/capsule_prove/target/", "/release/prove", "prove");

#[cfg(feature = "nonos-capsule-prove")]
pub(super) const PROVE_NONOS_ID_CERT_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("prove", "nonos_id_cert");

#[cfg(feature = "nonos-capsule-prove")]
pub(super) const PROVE_MANIFEST_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("prove", "manifest");

#[cfg(feature = "nonos-capsule-prove")]
pub(super) const PROVE_ATTESTATION_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("prove", "zk_trailer");

// A capsule built in with an empty file never compiles (B-02).
#[cfg(feature = "nonos-capsule-prove")]
#[cfg(not(feature = "nonos-capsule-blobs"))]
const _: () = assert!(
    !PROVE_ELF.is_empty()
        && !PROVE_NONOS_ID_CERT_BYTES.is_empty()
        && !PROVE_MANIFEST_BYTES.is_empty()
        && !PROVE_ATTESTATION_BYTES.is_empty(),
    "capsule_prove built in with an empty image"
);

#[cfg(not(feature = "nonos-capsule-prove"))]
pub(super) const PROVE_ELF: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-prove"))]
pub(super) const PROVE_NONOS_ID_CERT_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-prove"))]
pub(super) const PROVE_MANIFEST_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-prove"))]
pub(super) const PROVE_ATTESTATION_BYTES: &[u8] = &[];
