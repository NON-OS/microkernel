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

//! The entropy capsule built-in image pieces: ELF, identity certificate,
//! manifest and attestation trailer under `nonos-capsule-entropy`, with a
//! compile-time non-empty check, and empty slices otherwise.

#[cfg(feature = "nonos-capsule-entropy")]
pub(super) const ENTROPY_ELF: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_elf!("../../../userland/capsule_entropy/target/", "/release/entropy", "entropy");

#[cfg(feature = "nonos-capsule-entropy")]
pub(super) const ENTROPY_NONOS_ID_CERT_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("entropy", "nonos_id_cert");

#[cfg(feature = "nonos-capsule-entropy")]
pub(super) const ENTROPY_MANIFEST_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("entropy", "manifest");

#[cfg(feature = "nonos-capsule-entropy")]
pub(super) const ENTROPY_ATTESTATION_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("entropy", "zk_trailer");

// A capsule built in with an empty file never compiles (B-02).
#[cfg(feature = "nonos-capsule-entropy")]
#[cfg(not(feature = "nonos-capsule-blobs"))]
const _: () = assert!(
    !ENTROPY_ELF.is_empty()
        && !ENTROPY_NONOS_ID_CERT_BYTES.is_empty()
        && !ENTROPY_MANIFEST_BYTES.is_empty()
        && !ENTROPY_ATTESTATION_BYTES.is_empty(),
    "entropy_capsule built in with an empty image"
);

#[cfg(not(feature = "nonos-capsule-entropy"))]
pub(super) const ENTROPY_ELF: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-entropy"))]
pub(super) const ENTROPY_NONOS_ID_CERT_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-entropy"))]
pub(super) const ENTROPY_MANIFEST_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-entropy"))]
pub(super) const ENTROPY_ATTESTATION_BYTES: &[u8] = &[];
