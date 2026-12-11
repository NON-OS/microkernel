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

//! The ELF of the chat window, identity certificate, signed manifest and
//! attestation trailer, baked at build time. Empty when the feature is off,
//! so the spawn compiles either way and admits nothing.

#[cfg(feature = "nonos-capsule-simplex-ui")]
pub(crate) const SIMPLEX_UI_ELF: crate::kernel_core::capsule_piece::Piece = crate::capsule_elf!(
    "../../../userland/capsule_simplex_ui/target/",
    "/release/simplex_ui",
    "simplex_ui"
);

#[cfg(feature = "nonos-capsule-simplex-ui")]
pub(crate) const SIMPLEX_UI_NONOS_ID_CERT_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("simplex_ui", "nonos_id_cert");

#[cfg(feature = "nonos-capsule-simplex-ui")]
pub(crate) const SIMPLEX_UI_MANIFEST_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("simplex_ui", "manifest");

#[cfg(feature = "nonos-capsule-simplex-ui")]
pub(crate) const SIMPLEX_UI_ATTESTATION_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("simplex_ui", "zk_trailer");

// A capsule built in with an empty file never compiles (B-02).
#[cfg(feature = "nonos-capsule-simplex-ui")]
#[cfg(not(feature = "nonos-capsule-blobs"))]
const _: () = assert!(
    !SIMPLEX_UI_ELF.is_empty()
        && !SIMPLEX_UI_NONOS_ID_CERT_BYTES.is_empty()
        && !SIMPLEX_UI_MANIFEST_BYTES.is_empty()
        && !SIMPLEX_UI_ATTESTATION_BYTES.is_empty(),
    "capsule_simplex_ui built in with an empty image"
);

#[cfg(not(feature = "nonos-capsule-simplex-ui"))]
pub(crate) const SIMPLEX_UI_ELF: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-simplex-ui"))]
pub(crate) const SIMPLEX_UI_NONOS_ID_CERT_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-simplex-ui"))]
pub(crate) const SIMPLEX_UI_MANIFEST_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-simplex-ui"))]
pub(crate) const SIMPLEX_UI_ATTESTATION_BYTES: &[u8] = &[];
