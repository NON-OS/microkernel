// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

//! `spawn_driver_i2c_pci_capsule`: checks the PCI I2C controller driver
//! capsule against the baked trust anchor and starts it as `driver.i2c_pci0`
//! on port 4230, asking for IPC, Memory, Driver, DeviceEnum and Mmio.

use super::embed::{
    DRIVER_I2C_PCI_ATTESTATION_BYTES, DRIVER_I2C_PCI_ELF, DRIVER_I2C_PCI_MANIFEST_BYTES,
    DRIVER_I2C_PCI_NONOS_ID_CERT_BYTES,
};
use super::state;
use crate::capabilities::Capability;
use crate::kernel_core::process_spawn::capsule_spawn::{self, CapsuleSpecVerified};
use crate::security::nonos_id_cert::IdCertVerifyError;
use crate::security::nonos_trust_anchor::{
    decode as decode_trust_anchor, BAKED_TRUST_ANCHOR_POLICY,
};

pub use crate::kernel_core::process_spawn::capsule_spawn::SpawnError;

const SERVICE_NAME: &str = "driver.i2c_pci0";
const SERVICE_PORT: u32 = 4230;
const REPLY_INBOX: &str = "endpoint.4294967318";
const REPLY_PORT: u32 = 4231;
const TARGET_TRIPLE: &str = env!("NONOS_USER_TARGET");

pub fn spawn_driver_i2c_pci_capsule() -> Result<(), SpawnError> {
    let trust_anchor = decode_trust_anchor(BAKED_TRUST_ANCHOR_POLICY)
        .map_err(|_| SpawnError::NonosIdCertRejected(IdCertVerifyError::TrustAnchorPolicy))?;
    let spec = CapsuleSpecVerified {
        name: SERVICE_NAME,
        service_port: SERVICE_PORT,
        reply_inbox: REPLY_INBOX,
        reply_port: REPLY_PORT,
        elf: DRIVER_I2C_PCI_ELF,
        nonos_id_cert_bytes: DRIVER_I2C_PCI_NONOS_ID_CERT_BYTES,
        manifest_bytes: DRIVER_I2C_PCI_MANIFEST_BYTES,
        attestation_trailer: DRIVER_I2C_PCI_ATTESTATION_BYTES,
        target_triple: TARGET_TRIPLE,
        requested_caps: Capability::IPC.bit()
            | Capability::Memory.bit()
            // The optional Debug of the manifest, for the driver "i2c-pci:" lines;
            // 0 unless the kernel is built with capsule-serial-debug.
            | crate::capabilities::serial_debug_cap()
            | Capability::Driver.bit()
            | Capability::DeviceEnum.bit()
            | Capability::Mmio.bit(),
        debug_tag: b"[DRIVER-I2C-PCI] load_elf_executable error:",
    };
    let pid = capsule_spawn::spawn_verified(&spec, &trust_anchor, None)?;
    state::set_alive(pid);
    Ok(())
}
