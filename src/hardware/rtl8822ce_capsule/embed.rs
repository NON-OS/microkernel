// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Embedded `driver_rtl8822ce` capsule pieces: ELF, NONOS ID cert, manifest
//! and attestation trailer under `nonos-capsule-driver-rtl8822ce`, empty
//! slices otherwise; a const assert rejects an empty built-in image.

#[cfg(feature = "nonos-capsule-driver-rtl8822ce")]
pub(super) const DRIVER_RTL8822CE_ELF: crate::kernel_core::capsule_piece::Piece = crate::capsule_elf!(
    "../../../userland/capsule_driver_rtl8822ce/target/",
    "/release/driver_rtl8822ce",
    "driver_rtl8822ce"
);

#[cfg(feature = "nonos-capsule-driver-rtl8822ce")]
pub(super) const DRIVER_RTL8822CE_NONOS_ID_CERT_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("driver_rtl8822ce", "nonos_id_cert");

#[cfg(feature = "nonos-capsule-driver-rtl8822ce")]
pub(super) const DRIVER_RTL8822CE_MANIFEST_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("driver_rtl8822ce", "manifest");

#[cfg(feature = "nonos-capsule-driver-rtl8822ce")]
pub(super) const DRIVER_RTL8822CE_ATTESTATION_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("driver_rtl8822ce", "zk_trailer");

// A capsule built in with an empty file never compiles (B-02).
#[cfg(feature = "nonos-capsule-driver-rtl8822ce")]
#[cfg(not(feature = "nonos-capsule-blobs"))]
const _: () = assert!(
    !DRIVER_RTL8822CE_ELF.is_empty()
        && !DRIVER_RTL8822CE_NONOS_ID_CERT_BYTES.is_empty()
        && !DRIVER_RTL8822CE_MANIFEST_BYTES.is_empty()
        && !DRIVER_RTL8822CE_ATTESTATION_BYTES.is_empty(),
    "rtl8822ce_capsule built in with an empty image"
);

#[cfg(not(feature = "nonos-capsule-driver-rtl8822ce"))]
pub(super) const DRIVER_RTL8822CE_ELF: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-driver-rtl8822ce"))]
pub(super) const DRIVER_RTL8822CE_NONOS_ID_CERT_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-driver-rtl8822ce"))]
pub(super) const DRIVER_RTL8822CE_MANIFEST_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-driver-rtl8822ce"))]
pub(super) const DRIVER_RTL8822CE_ATTESTATION_BYTES: &[u8] = &[];
