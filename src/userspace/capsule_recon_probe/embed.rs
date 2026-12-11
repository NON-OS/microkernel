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

//! The scope-checked HTTP probe capsule baked ELF, ID cert, signed manifest
//! and attestation trailer (`RECON_PROBE_*`), empty without
//! `nonos-capsule-recon-probe`; an empty built-in image fails the build.

#[cfg(feature = "nonos-capsule-recon-probe")]
pub(crate) const RECON_PROBE_ELF: crate::kernel_core::capsule_piece::Piece = crate::capsule_elf!(
    "../../../userland/capsule_recon_probe/target/",
    "/release/recon_probe",
    "recon_probe"
);

#[cfg(feature = "nonos-capsule-recon-probe")]
pub(crate) const RECON_PROBE_NONOS_ID_CERT_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("recon_probe", "nonos_id_cert");

#[cfg(feature = "nonos-capsule-recon-probe")]
pub(crate) const RECON_PROBE_MANIFEST_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("recon_probe", "manifest");

#[cfg(feature = "nonos-capsule-recon-probe")]
pub(crate) const RECON_PROBE_ATTESTATION_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("recon_probe", "zk_trailer");

// A capsule built in with an empty file never compiles (B-02).
#[cfg(feature = "nonos-capsule-recon-probe")]
#[cfg(not(feature = "nonos-capsule-blobs"))]
const _: () = assert!(
    !RECON_PROBE_ELF.is_empty()
        && !RECON_PROBE_NONOS_ID_CERT_BYTES.is_empty()
        && !RECON_PROBE_MANIFEST_BYTES.is_empty()
        && !RECON_PROBE_ATTESTATION_BYTES.is_empty(),
    "capsule_recon_probe built in with an empty image"
);
