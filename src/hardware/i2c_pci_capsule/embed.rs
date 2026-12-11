// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

//! The PCI I2C controller driver capsule built-in ELF, ID certificate,
//! manifest and attestation trailer under `nonos-capsule-driver-i2c-pci`;
//! empty without it, and an empty piece fails the build.

#[cfg(feature = "nonos-capsule-driver-i2c-pci")]
pub(super) const DRIVER_I2C_PCI_ELF: crate::kernel_core::capsule_piece::Piece = crate::capsule_elf!(
    "../../../userland/capsule_driver_i2c_pci/target/",
    "/release/driver_i2c_pci",
    "driver_i2c_pci"
);

#[cfg(feature = "nonos-capsule-driver-i2c-pci")]
pub(super) const DRIVER_I2C_PCI_NONOS_ID_CERT_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("driver_i2c_pci", "nonos_id_cert");

#[cfg(feature = "nonos-capsule-driver-i2c-pci")]
pub(super) const DRIVER_I2C_PCI_MANIFEST_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("driver_i2c_pci", "manifest");

#[cfg(feature = "nonos-capsule-driver-i2c-pci")]
pub(super) const DRIVER_I2C_PCI_ATTESTATION_BYTES: crate::kernel_core::capsule_piece::Piece =
    crate::capsule_trust!("driver_i2c_pci", "zk_trailer");

// A capsule built in with an empty file never compiles (B-02).
#[cfg(feature = "nonos-capsule-driver-i2c-pci")]
#[cfg(not(feature = "nonos-capsule-blobs"))]
const _: () = assert!(
    !DRIVER_I2C_PCI_ELF.is_empty()
        && !DRIVER_I2C_PCI_NONOS_ID_CERT_BYTES.is_empty()
        && !DRIVER_I2C_PCI_MANIFEST_BYTES.is_empty()
        && !DRIVER_I2C_PCI_ATTESTATION_BYTES.is_empty(),
    "i2c_pci_capsule built in with an empty image"
);

#[cfg(not(feature = "nonos-capsule-driver-i2c-pci"))]
pub(super) const DRIVER_I2C_PCI_ELF: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-driver-i2c-pci"))]
pub(super) const DRIVER_I2C_PCI_NONOS_ID_CERT_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-driver-i2c-pci"))]
pub(super) const DRIVER_I2C_PCI_MANIFEST_BYTES: &[u8] = &[];

#[cfg(not(feature = "nonos-capsule-driver-i2c-pci"))]
pub(super) const DRIVER_I2C_PCI_ATTESTATION_BYTES: &[u8] = &[];
