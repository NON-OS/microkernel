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

//! The ELF of the personality, identity certificate, signed manifest and
//! attestation trailer, baked at build time. Empty when the feature is
//! off, so the spawn plan compiles either way and admits nothing.

#[cfg(feature = "nonos-capsule-linux")]
pub(crate) const LINUX_ELF: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_elf!("../../../userland/capsule_linux/target/", "/release/linux", "linux");

#[cfg(feature = "nonos-capsule-linux")]
pub(crate) const LINUX_NONOS_ID_CERT_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("linux", "nonos_id_cert");

#[cfg(feature = "nonos-capsule-linux")]
pub(crate) const LINUX_MANIFEST_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("linux", "manifest");

#[cfg(feature = "nonos-capsule-linux")]
pub(crate) const LINUX_ATTESTATION_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("linux", "zk_trailer");

// A capsule built in with an empty file never compiles (B-02).
#[cfg(feature = "nonos-capsule-linux")]
#[cfg(not(feature = "nonos-capsule-blobs"))]
const _: () = assert!(
    !LINUX_ELF.is_empty()
        && !LINUX_NONOS_ID_CERT_BYTES.is_empty()
        && !LINUX_MANIFEST_BYTES.is_empty()
        && !LINUX_ATTESTATION_BYTES.is_empty(),
    "capsule_linux built in with an empty image"
);

#[cfg(not(feature = "nonos-capsule-linux"))]
pub(crate) const LINUX_ELF: &[u8] = &[];
#[cfg(not(feature = "nonos-capsule-linux"))]
pub(crate) const LINUX_NONOS_ID_CERT_BYTES: &[u8] = &[];
#[cfg(not(feature = "nonos-capsule-linux"))]
pub(crate) const LINUX_MANIFEST_BYTES: &[u8] = &[];
#[cfg(not(feature = "nonos-capsule-linux"))]
pub(crate) const LINUX_ATTESTATION_BYTES: &[u8] = &[];
