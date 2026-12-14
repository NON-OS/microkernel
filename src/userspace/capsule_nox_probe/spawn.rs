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

//! Spawn nox_probe, a development image check of nox_settle on the local
//! chain (userland/capsule_nox_probe): it asks one READ of each contract and
//! says on the serial line which pins held. IPC to nox_settle, and Debug for
//! its lines; no network of its own.

use super::embed::{
    NOX_PROBE_ATTESTATION_BYTES, NOX_PROBE_ELF, NOX_PROBE_MANIFEST_BYTES,
    NOX_PROBE_NONOS_ID_CERT_BYTES,
};
use super::state;
use crate::capabilities::Capability;
use crate::kernel_core::process_spawn::capsule_spawn::{self, CapsuleSpecVerified, SpawnError};
use crate::security::nonos_id_cert::IdCertVerifyError;
use crate::security::nonos_trust_anchor::{
    decode as decode_trust_anchor, BAKED_TRUST_ANCHOR_POLICY,
};

const SERVICE_NAME: &str = "nox_probe";
const SERVICE_PORT: u32 = 5208;
const REPLY_INBOX: &str = "endpoint.nox_probe.reply";
const REPLY_PORT: u32 = 5209;
const TARGET_TRIPLE: &str = env!("NONOS_USER_TARGET");

pub fn spawn_nox_probe_capsule() -> Result<(), SpawnError> {
    let trust_anchor = decode_trust_anchor(BAKED_TRUST_ANCHOR_POLICY)
        .map_err(|_| SpawnError::NonosIdCertRejected(IdCertVerifyError::TrustAnchorPolicy))?;
    let spec = CapsuleSpecVerified {
        name: SERVICE_NAME,
        service_port: SERVICE_PORT,
        reply_inbox: REPLY_INBOX,
        reply_port: REPLY_PORT,
        elf: NOX_PROBE_ELF,
        nonos_id_cert_bytes: NOX_PROBE_NONOS_ID_CERT_BYTES,
        manifest_bytes: NOX_PROBE_MANIFEST_BYTES,
        attestation_trailer: NOX_PROBE_ATTESTATION_BYTES,
        target_triple: TARGET_TRIPLE,
        requested_caps: Capability::CoreExec.bit()
            | Capability::IPC.bit()
            | Capability::Memory.bit()
            | crate::capabilities::serial_debug_cap(),
        debug_tag: b"[NOX-PROBE] load_elf_executable error:",
    };
    let pid = capsule_spawn::spawn_verified(&spec, &trust_anchor, None)?;
    state::set_alive(pid);
    Ok(())
}
