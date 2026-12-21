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
//! The stage reaper baked ELF, ID cert, signed manifest and attestation
//! trailer (`REAPER_*`); an empty built-in image fails the build.

pub(crate) const REAPER_ELF: crate::kernel_core::capsule_piece::Piece = crate::capsule_elf!(
    "../../../userland/capsule_stage_reaper/target/",
    "/release/stage_reaper",
    "stage_reaper"
);

pub(crate) const REAPER_NONOS_ID_CERT_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("stage_reaper", "nonos_id_cert");

pub(crate) const REAPER_MANIFEST_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("stage_reaper", "manifest");

pub(crate) const REAPER_ATTESTATION_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("stage_reaper", "zk_trailer");

// A capsule built in with an empty file never compiles (B-02).
#[cfg(not(feature = "nonos-capsule-blobs"))]
const _: () = assert!(
    !REAPER_ELF.is_empty()
        && !REAPER_NONOS_ID_CERT_BYTES.is_empty()
        && !REAPER_MANIFEST_BYTES.is_empty()
        && !REAPER_ATTESTATION_BYTES.is_empty(),
    "capsule_stage_reaper built in with an empty image"
);
