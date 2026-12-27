// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

//! `spawn_driver_i2c_hid_second_capsule` starts a second I2C HID input
//! driver, the same image as `driver.i2c_hid0`, as `driver.i2c_hid1` on port
//! 4308 through the verified spawn path. Each instance drives one device, so
//! a laptop's touchpad and its I2C keyboard are driven by two processes,
//! each reaching its own device alone through `driver.i2c_pci0`.

use super::super::embed::{
    DRIVER_I2C_HID_ATTESTATION_BYTES, DRIVER_I2C_HID_ELF, DRIVER_I2C_HID_MANIFEST_BYTES,
    DRIVER_I2C_HID_NONOS_ID_CERT_BYTES,
};
use crate::capabilities::Capability;
use crate::kernel_core::process_spawn::capsule_spawn::{self, CapsuleSpecVerified, SpawnError};
use crate::security::nonos_id_cert::IdCertVerifyError;
use crate::security::nonos_trust_anchor::{
    decode as decode_trust_anchor, BAKED_TRUST_ANCHOR_POLICY,
};
use crate::services::lifecycle::CapsuleState;

const SERVICE_NAME: &str = "driver.i2c_hid1";
const SERVICE_PORT: u32 = 4308;
const REPLY_INBOX: &str = "endpoint.driver.i2c_hid1.reply";
const REPLY_PORT: u32 = 4309;
const TARGET_TRIPLE: &str = env!("NONOS_USER_TARGET");

static STATE: CapsuleState = CapsuleState::new();

pub fn spawn_driver_i2c_hid_second_capsule() -> Result<(), SpawnError> {
    let trust_anchor = decode_trust_anchor(BAKED_TRUST_ANCHOR_POLICY)
        .map_err(|_| SpawnError::NonosIdCertRejected(IdCertVerifyError::TrustAnchorPolicy))?;
    let spec = CapsuleSpecVerified {
        name: SERVICE_NAME,
        service_port: SERVICE_PORT,
        reply_inbox: REPLY_INBOX,
        reply_port: REPLY_PORT,
        elf: DRIVER_I2C_HID_ELF,
        nonos_id_cert_bytes: DRIVER_I2C_HID_NONOS_ID_CERT_BYTES,
        manifest_bytes: DRIVER_I2C_HID_MANIFEST_BYTES,
        attestation_trailer: DRIVER_I2C_HID_ATTESTATION_BYTES,
        target_triple: TARGET_TRIPLE,
        requested_caps: Capability::IPC.bit()
            | Capability::Memory.bit()
            | Capability::InputSource.bit()
            | crate::capabilities::serial_debug_cap(),
        debug_tag: b"[DRIVER-I2C-HID1] load_elf_executable error:",
    };
    let pid = capsule_spawn::spawn_verified(&spec, &trust_anchor, None)?;
    STATE.set_alive(pid);
    Ok(())
}

pub fn second_state() -> &'static CapsuleState {
    &STATE
}
