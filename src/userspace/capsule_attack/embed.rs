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

//! The attack self-test capsule baked ELF, ID cert, signed manifest and
//! attestation trailer (`ATTACK_*`); an empty built-in image fails the build.

pub(crate) const ATTACK_ELF: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_elf!("../../../userland/capsule_attack/target/", "/release/attack", "attack");

pub(crate) const ATTACK_NONOS_ID_CERT_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("attack", "nonos_id_cert");

pub(crate) const ATTACK_MANIFEST_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("attack", "manifest");

pub(crate) const ATTACK_ATTESTATION_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("attack", "zk_trailer");

// A capsule built in with an empty file never compiles (B-02).
#[cfg(not(feature = "nonos-capsule-blobs"))]
const _: () = assert!(
    !ATTACK_ELF.is_empty()
        && !ATTACK_NONOS_ID_CERT_BYTES.is_empty()
        && !ATTACK_MANIFEST_BYTES.is_empty()
        && !ATTACK_ATTESTATION_BYTES.is_empty(),
    "capsule_attack built in with an empty image"
);
