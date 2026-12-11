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

//! The VFS pool capsule built-in ELF, ID certificate, manifest and
//! attestation trailer under `nonos-capsule-vfs`; empty without it, and an
//! empty piece fails the build.

#[cfg(feature = "nonos-capsule-vfs")]
pub(super) const VFS_ELF: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_elf!("../../../userland/capsule_vfs/target/", "/release/vfs", "vfs");

#[cfg(feature = "nonos-capsule-vfs")]
pub(super) const VFS_NONOS_ID_CERT_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("vfs", "nonos_id_cert");

#[cfg(feature = "nonos-capsule-vfs")]
pub(super) const VFS_MANIFEST_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("vfs", "manifest");

#[cfg(feature = "nonos-capsule-vfs")]
pub(super) const VFS_ATTESTATION_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("vfs", "zk_trailer");

// A capsule built in with an empty file never compiles (B-02).
#[cfg(feature = "nonos-capsule-vfs")]
#[cfg(not(feature = "nonos-capsule-blobs"))]
const _: () = assert!(
    !VFS_ELF.is_empty()
        && !VFS_NONOS_ID_CERT_BYTES.is_empty()
        && !VFS_MANIFEST_BYTES.is_empty()
        && !VFS_ATTESTATION_BYTES.is_empty(),
    "vfs_capsule built in with an empty image"
);

#[cfg(not(feature = "nonos-capsule-vfs"))]
pub(super) const VFS_ELF: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-vfs"))]
pub(super) const VFS_NONOS_ID_CERT_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-vfs"))]
pub(super) const VFS_MANIFEST_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-vfs"))]
pub(super) const VFS_ATTESTATION_BYTES: &[u8] = &[];
