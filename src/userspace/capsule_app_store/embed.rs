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

//! Build-time embed of the marketplace window.

#[cfg(feature = "nonos-capsule-app-store")]
pub(crate) const APP_STORE_ELF: crate::kernel_core::capsule_piece::Piece = crate::capsule_elf!(
    "../../../userland/capsule_app_store/target/",
    "/release/app_store",
    "app_store"
);

#[cfg(feature = "nonos-capsule-app-store")]
pub(crate) const APP_STORE_NONOS_ID_CERT_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("app_store", "nonos_id_cert");

#[cfg(feature = "nonos-capsule-app-store")]
pub(crate) const APP_STORE_MANIFEST_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("app_store", "manifest");

#[cfg(feature = "nonos-capsule-app-store")]
pub(crate) const APP_STORE_ATTESTATION_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("app_store", "zk_trailer");

// A capsule built in with an empty file never compiles (B-02).
#[cfg(feature = "nonos-capsule-app-store")]
#[cfg(not(feature = "nonos-capsule-blobs"))]
const _: () = assert!(
    !APP_STORE_ELF.is_empty()
        && !APP_STORE_NONOS_ID_CERT_BYTES.is_empty()
        && !APP_STORE_MANIFEST_BYTES.is_empty()
        && !APP_STORE_ATTESTATION_BYTES.is_empty(),
    "capsule_app_store built in with an empty image"
);

#[cfg(not(feature = "nonos-capsule-app-store"))]
pub(crate) const APP_STORE_ELF: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-app-store"))]
pub(crate) const APP_STORE_NONOS_ID_CERT_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-app-store"))]
pub(crate) const APP_STORE_MANIFEST_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-app-store"))]
pub(crate) const APP_STORE_ATTESTATION_BYTES: &[u8] = &[];
