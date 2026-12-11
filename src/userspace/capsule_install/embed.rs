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

//! The ELF of the installer, identity certificate, signed manifest and
//! attestation trailer, baked at build time. Empty when the feature is off,
//! so the spawn plan compiles either way and admits nothing.

#[cfg(feature = "nonos-capsule-install")]
pub(crate) const INSTALL_ELF: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_elf!("../../../userland/capsule_install/target/", "/release/install", "install");

#[cfg(feature = "nonos-capsule-install")]
pub(crate) const INSTALL_NONOS_ID_CERT_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("install", "nonos_id_cert");

#[cfg(feature = "nonos-capsule-install")]
pub(crate) const INSTALL_MANIFEST_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("install", "manifest");

#[cfg(feature = "nonos-capsule-install")]
pub(crate) const INSTALL_ATTESTATION_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("install", "zk_trailer");

// A capsule built in with an empty file never compiles (B-02).
#[cfg(feature = "nonos-capsule-install")]
#[cfg(not(feature = "nonos-capsule-blobs"))]
const _: () = assert!(
    !INSTALL_ELF.is_empty()
        && !INSTALL_NONOS_ID_CERT_BYTES.is_empty()
        && !INSTALL_MANIFEST_BYTES.is_empty()
        && !INSTALL_ATTESTATION_BYTES.is_empty(),
    "capsule_install built in with an empty image"
);

#[cfg(not(feature = "nonos-capsule-install"))]
pub(crate) const INSTALL_ELF: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-install"))]
pub(crate) const INSTALL_NONOS_ID_CERT_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-install"))]
pub(crate) const INSTALL_MANIFEST_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-install"))]
pub(crate) const INSTALL_ATTESTATION_BYTES: &[u8] = &[];
