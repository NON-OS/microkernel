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

//! `spawn_tide_capsule` starts `engine.tide` through the verified spawn path,
//! adding `DriveModels` on a dev-attest kernel only; on aarch64 Tide starts
//! with a nonos-start header the kernel fills with hwcap words.

use super::embed::{
    TIDE_ATTESTATION_BYTES, TIDE_ELF, TIDE_MANIFEST_BYTES, TIDE_NONOS_ID_CERT_BYTES,
};
use super::grant::dev_drive_models;
use super::state;
use crate::capabilities::Capability;
use crate::kernel_core::process_spawn::capsule_spawn::{self, CapsuleSpecVerified};
use crate::security::nonos_id_cert::IdCertVerifyError;
use crate::security::nonos_trust_anchor::{
    decode as decode_trust_anchor, NonosTrustAnchorPolicy, BAKED_TRUST_ANCHOR_POLICY,
};

use crate::kernel_core::process_spawn::capsule_spawn::SpawnError;

const SERVICE_NAME: &str = "engine.tide";
const SERVICE_PORT: u32 = 4620;
const REPLY_INBOX: &str = "endpoint.tide.reply";
const REPLY_PORT: u32 = 4621;
const TARGET_TRIPLE: &str = env!("NONOS_USER_TARGET");

pub fn spawn_tide_capsule() -> Result<(), SpawnError> {
    let trust_anchor = decode_trust_anchor(BAKED_TRUST_ANCHOR_POLICY)
        .map_err(|_| SpawnError::NonosIdCertRejected(IdCertVerifyError::TrustAnchorPolicy))?;
    let spec = CapsuleSpecVerified {
        name: SERVICE_NAME,
        service_port: SERVICE_PORT,
        reply_inbox: REPLY_INBOX,
        reply_port: REPLY_PORT,
        elf: TIDE_ELF,
        nonos_id_cert_bytes: TIDE_NONOS_ID_CERT_BYTES,
        manifest_bytes: TIDE_MANIFEST_BYTES,
        attestation_trailer: TIDE_ATTESTATION_BYTES,
        target_triple: TARGET_TRIPLE,
        requested_caps: Capability::IPC.bit()
            | Capability::Memory.bit()
            | Capability::FileSystem.bit()
            | Capability::GraphicsSurfaceCreate.bit()
            | Capability::StoreWrite.bit()
            | Capability::StreamImport.bit()
            | dev_drive_models()
            | crate::capabilities::serial_debug_cap(),
        debug_tag: b"",
    };
    let pid = spawn(&spec, &trust_anchor)?;
    state::set_alive(pid);
    Ok(())
}

/// On aarch64 Tide starts with an empty nonos-start/1 header, which
/// `process::set_argv` fills with the hwcap of the kernel and hwcap2 words
/// (`cpu/start_words.rs`): EL0 cannot read the ID registers, and Tide
/// declares the dot-product and SME classes from those words. Elsewhere it
/// starts with no argv, as before.
#[cfg(target_arch = "aarch64")]
fn spawn(spec: &CapsuleSpecVerified, anchor: &NonosTrustAnchorPolicy) -> Result<u32, SpawnError> {
    use crate::arch::aarch64::cpu::start_words::{END, MAGIC};
    use alloc::string::String;
    let argv = alloc::vec![String::from(MAGIC), String::from(END)];
    capsule_spawn::spawn_verified_with_argv(spec, anchor, None, argv)
}

#[cfg(not(target_arch = "aarch64"))]
fn spawn(spec: &CapsuleSpecVerified, anchor: &NonosTrustAnchorPolicy) -> Result<u32, SpawnError> {
    capsule_spawn::spawn_verified(spec, anchor, None)
}
