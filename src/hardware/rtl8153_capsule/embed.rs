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

//! The Realtek RTL8153 USB Ethernet driver capsule built-in ELF, ID
//! certificate, manifest and attestation trailer under
//! `nonos-capsule-driver-rtl8153`; an empty piece fails the build.

#[cfg(feature = "nonos-capsule-driver-rtl8153")]
pub(super) const DRIVER_RTL8153_ELF: crate::kernel_core::capsule_piece::Piece = crate::capsule_elf!(
    "../../../userland/capsule_driver_rtl8153/target/",
    "/release/driver_rtl8153",
    "driver_rtl8153"
);

#[cfg(feature = "nonos-capsule-driver-rtl8153")]
pub(super) const DRIVER_RTL8153_NONOS_ID_CERT_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("driver_rtl8153", "nonos_id_cert");

#[cfg(feature = "nonos-capsule-driver-rtl8153")]
pub(super) const DRIVER_RTL8153_MANIFEST_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("driver_rtl8153", "manifest");

#[cfg(feature = "nonos-capsule-driver-rtl8153")]
pub(super) const DRIVER_RTL8153_ATTESTATION_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("driver_rtl8153", "zk_trailer");

// A capsule built in with an empty file never compiles (B-02).
#[cfg(feature = "nonos-capsule-driver-rtl8153")]
#[cfg(not(feature = "nonos-capsule-blobs"))]
const _: () = assert!(
    !DRIVER_RTL8153_ELF.is_empty()
        && !DRIVER_RTL8153_NONOS_ID_CERT_BYTES.is_empty()
        && !DRIVER_RTL8153_MANIFEST_BYTES.is_empty()
        && !DRIVER_RTL8153_ATTESTATION_BYTES.is_empty(),
    "rtl8153_capsule built in with an empty image"
);

#[cfg(not(feature = "nonos-capsule-driver-rtl8153"))]
pub(super) const DRIVER_RTL8153_ELF: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-driver-rtl8153"))]
pub(super) const DRIVER_RTL8153_NONOS_ID_CERT_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-driver-rtl8153"))]
pub(super) const DRIVER_RTL8153_MANIFEST_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-driver-rtl8153"))]
pub(super) const DRIVER_RTL8153_ATTESTATION_BYTES: &[u8] = &[];
