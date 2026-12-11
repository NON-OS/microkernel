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

//! The desktop shell capsule baked ELF, ID cert, signed manifest and
//! attestation trailer (`DESKTOP_SHELL_*`), empty without
//! `nonos-capsule-desktop-shell`; an empty built-in image fails the build.

#[cfg(feature = "nonos-capsule-desktop-shell")]
pub(crate) const DESKTOP_SHELL_ELF: crate::kernel_core::capsule_piece::Piece = crate::capsule_elf!(
    "../../../userland/capsule_desktop_shell/target/",
    "/release/desktop_shell",
    "desktop_shell"
);

#[cfg(feature = "nonos-capsule-desktop-shell")]
pub(crate) const DESKTOP_SHELL_NONOS_ID_CERT_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("desktop_shell", "nonos_id_cert");

#[cfg(feature = "nonos-capsule-desktop-shell")]
pub(crate) const DESKTOP_SHELL_MANIFEST_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("desktop_shell", "manifest");

#[cfg(feature = "nonos-capsule-desktop-shell")]
pub(crate) const DESKTOP_SHELL_ATTESTATION_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("desktop_shell", "zk_trailer");

// A capsule built in with an empty file never compiles (B-02).
#[cfg(feature = "nonos-capsule-desktop-shell")]
#[cfg(not(feature = "nonos-capsule-blobs"))]
const _: () = assert!(
    !DESKTOP_SHELL_ELF.is_empty()
        && !DESKTOP_SHELL_NONOS_ID_CERT_BYTES.is_empty()
        && !DESKTOP_SHELL_MANIFEST_BYTES.is_empty()
        && !DESKTOP_SHELL_ATTESTATION_BYTES.is_empty(),
    "capsule_desktop_shell built in with an empty image"
);

#[cfg(not(feature = "nonos-capsule-desktop-shell"))]
pub(crate) const DESKTOP_SHELL_ELF: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-desktop-shell"))]
pub(crate) const DESKTOP_SHELL_NONOS_ID_CERT_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-desktop-shell"))]
pub(crate) const DESKTOP_SHELL_MANIFEST_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-desktop-shell"))]
pub(crate) const DESKTOP_SHELL_ATTESTATION_BYTES: &[u8] = &[];
