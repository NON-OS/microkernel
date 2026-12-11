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

//! The Shield wallet vector test capsule baked ELF, ID cert, signed
//! manifest and attestation trailer (`SHIELD_VECTORS_*`); an empty built-in
//! image fails the build.

pub(crate) const SHIELD_VECTORS_ELF: crate::kernel_core::capsule_piece::Piece = crate::capsule_elf!(
    "../../../userland/capsule_shield_vectors/target/",
    "/release/shield_vectors",
    "shield_vectors"
);

pub(crate) const SHIELD_VECTORS_NONOS_ID_CERT_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("shield_vectors", "nonos_id_cert");

pub(crate) const SHIELD_VECTORS_MANIFEST_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("shield_vectors", "manifest");

pub(crate) const SHIELD_VECTORS_ATTESTATION_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("shield_vectors", "zk_trailer");

// A capsule built in with an empty file never compiles (B-02).
#[cfg(not(feature = "nonos-capsule-blobs"))]
const _: () = assert!(
    !SHIELD_VECTORS_ELF.is_empty()
        && !SHIELD_VECTORS_NONOS_ID_CERT_BYTES.is_empty()
        && !SHIELD_VECTORS_MANIFEST_BYTES.is_empty()
        && !SHIELD_VECTORS_ATTESTATION_BYTES.is_empty(),
    "capsule_shield_vectors built in with an empty image"
);
