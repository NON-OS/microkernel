// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Embedded `driver_rtl8852be` capsule pieces: ELF, NONOS ID cert, manifest
//! and attestation trailer under `nonos-capsule-driver-rtl8852be`, empty
//! slices otherwise; a const assert rejects an empty built-in image.

#[cfg(feature = "nonos-capsule-driver-rtl8852be")]
pub(super) const DRIVER_RTL8852BE_ELF: crate::kernel_core::capsule_piece::Piece = crate::capsule_elf!(
    "../../../userland/capsule_driver_rtl8852be/target/",
    "/release/driver_rtl8852be",
    "driver_rtl8852be"
);

#[cfg(feature = "nonos-capsule-driver-rtl8852be")]
pub(super) const DRIVER_RTL8852BE_NONOS_ID_CERT_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("driver_rtl8852be", "nonos_id_cert");

#[cfg(feature = "nonos-capsule-driver-rtl8852be")]
pub(super) const DRIVER_RTL8852BE_MANIFEST_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("driver_rtl8852be", "manifest");

#[cfg(feature = "nonos-capsule-driver-rtl8852be")]
pub(super) const DRIVER_RTL8852BE_ATTESTATION_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("driver_rtl8852be", "zk_trailer");

// A capsule built in with an empty file never compiles (B-02).
#[cfg(feature = "nonos-capsule-driver-rtl8852be")]
#[cfg(not(feature = "nonos-capsule-blobs"))]
const _: () = assert!(
    !DRIVER_RTL8852BE_ELF.is_empty()
        && !DRIVER_RTL8852BE_NONOS_ID_CERT_BYTES.is_empty()
        && !DRIVER_RTL8852BE_MANIFEST_BYTES.is_empty()
        && !DRIVER_RTL8852BE_ATTESTATION_BYTES.is_empty(),
    "rtl8852be_capsule built in with an empty image"
);

#[cfg(not(feature = "nonos-capsule-driver-rtl8852be"))]
pub(super) const DRIVER_RTL8852BE_ELF: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-driver-rtl8852be"))]
pub(super) const DRIVER_RTL8852BE_NONOS_ID_CERT_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-driver-rtl8852be"))]
pub(super) const DRIVER_RTL8852BE_MANIFEST_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-driver-rtl8852be"))]
pub(super) const DRIVER_RTL8852BE_ATTESTATION_BYTES: &[u8] = &[];
