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

//! The wallpaper catalog capsule baked ELF, ID cert, signed manifest and
//! attestation trailer (`WALLPAPER_CATALOG_*`), empty without its feature;
//! an empty built-in image fails the build.

#[cfg(feature = "nonos-capsule-wallpaper-catalog")]
pub(crate) const WALLPAPER_CATALOG_ELF: crate::kernel_core::capsule_piece::Piece = crate::capsule_elf!(
    "../../../userland/capsule_wallpaper_catalog/target/",
    "/release/wallpaper_catalog",
    "wallpaper_catalog"
);

#[cfg(feature = "nonos-capsule-wallpaper-catalog")]
pub(crate) const WALLPAPER_CATALOG_NONOS_ID_CERT_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("wallpaper_catalog", "nonos_id_cert");

#[cfg(feature = "nonos-capsule-wallpaper-catalog")]
pub(crate) const WALLPAPER_CATALOG_MANIFEST_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("wallpaper_catalog", "manifest");

#[cfg(feature = "nonos-capsule-wallpaper-catalog")]
pub(crate) const WALLPAPER_CATALOG_ATTESTATION_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("wallpaper_catalog", "zk_trailer");

// A capsule built in with an empty file never compiles (B-02).
#[cfg(feature = "nonos-capsule-wallpaper-catalog")]
#[cfg(not(feature = "nonos-capsule-blobs"))]
const _: () = assert!(
    !WALLPAPER_CATALOG_ELF.is_empty()
        && !WALLPAPER_CATALOG_NONOS_ID_CERT_BYTES.is_empty()
        && !WALLPAPER_CATALOG_MANIFEST_BYTES.is_empty()
        && !WALLPAPER_CATALOG_ATTESTATION_BYTES.is_empty(),
    "capsule_wallpaper_catalog built in with an empty image"
);

#[cfg(not(feature = "nonos-capsule-wallpaper-catalog"))]
pub(crate) const WALLPAPER_CATALOG_ELF: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-wallpaper-catalog"))]
pub(crate) const WALLPAPER_CATALOG_NONOS_ID_CERT_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-wallpaper-catalog"))]
pub(crate) const WALLPAPER_CATALOG_MANIFEST_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-wallpaper-catalog"))]
pub(crate) const WALLPAPER_CATALOG_ATTESTATION_BYTES: &[u8] = &[];
