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

//! The text editor app capsule baked ELF, ID cert, signed manifest and
//! attestation trailer (`TEXT_EDITOR_*`), empty without
//! `nonos-capsule-text-editor`; an empty built-in image fails the build.

#[cfg(feature = "nonos-capsule-text-editor")]
pub(crate) const TEXT_EDITOR_ELF: crate::kernel_core::capsule_piece::Piece = crate::capsule_elf!(
    "../../../userland/capsule_text_editor/target/",
    "/release/text_editor",
    "text_editor"
);

#[cfg(feature = "nonos-capsule-text-editor")]
pub(crate) const TEXT_EDITOR_NONOS_ID_CERT_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("text_editor", "nonos_id_cert");

#[cfg(feature = "nonos-capsule-text-editor")]
pub(crate) const TEXT_EDITOR_MANIFEST_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("text_editor", "manifest");

#[cfg(feature = "nonos-capsule-text-editor")]
pub(crate) const TEXT_EDITOR_ATTESTATION_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("text_editor", "zk_trailer");

// A capsule built in with an empty file never compiles (B-02).
#[cfg(feature = "nonos-capsule-text-editor")]
#[cfg(not(feature = "nonos-capsule-blobs"))]
const _: () = assert!(
    !TEXT_EDITOR_ELF.is_empty()
        && !TEXT_EDITOR_NONOS_ID_CERT_BYTES.is_empty()
        && !TEXT_EDITOR_MANIFEST_BYTES.is_empty()
        && !TEXT_EDITOR_ATTESTATION_BYTES.is_empty(),
    "capsule_text_editor built in with an empty image"
);

#[cfg(not(feature = "nonos-capsule-text-editor"))]
pub(crate) const TEXT_EDITOR_ELF: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-text-editor"))]
pub(crate) const TEXT_EDITOR_NONOS_ID_CERT_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-text-editor"))]
pub(crate) const TEXT_EDITOR_MANIFEST_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-text-editor"))]
pub(crate) const TEXT_EDITOR_ATTESTATION_BYTES: &[u8] = &[];
