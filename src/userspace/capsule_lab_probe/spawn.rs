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

//! Spawn lab.probe, a lab build's check of net.raw (userland/capsule_lab_probe):
//! it scans the lab's host through net.raw and says what it found on the
//! serial line. It holds both raw bits, which only a lab kernel lets it keep,
//! and Debug for its lines. Its arguments are the lab, as net.raw's are.

use super::embed::{
    LAB_PROBE_ATTESTATION_BYTES, LAB_PROBE_ELF, LAB_PROBE_MANIFEST_BYTES,
    LAB_PROBE_NONOS_ID_CERT_BYTES,
};
use super::lab_args::lab;
use super::state;
use crate::capabilities::Capability;
use crate::kernel_core::process_spawn::capsule_spawn::{self, CapsuleSpecVerified};
use crate::security::nonos_id_cert::IdCertVerifyError;
use crate::security::nonos_trust_anchor::{
    decode as decode_trust_anchor, BAKED_TRUST_ANCHOR_POLICY,
};

use crate::kernel_core::process_spawn::capsule_spawn::SpawnError;

const SERVICE_NAME: &str = "lab.probe";
const SERVICE_PORT: u32 = 4454;
const REPLY_INBOX: &str = "endpoint.lab.probe.reply";
const REPLY_PORT: u32 = 4455;
const TARGET_TRIPLE: &str = env!("NONOS_USER_TARGET");

pub fn spawn_lab_probe_capsule() -> Result<(), SpawnError> {
    let trust_anchor = decode_trust_anchor(BAKED_TRUST_ANCHOR_POLICY)
        .map_err(|_| SpawnError::NonosIdCertRejected(IdCertVerifyError::TrustAnchorPolicy))?;
    let spec = CapsuleSpecVerified {
        name: SERVICE_NAME,
        service_port: SERVICE_PORT,
        reply_inbox: REPLY_INBOX,
        reply_port: REPLY_PORT,
        elf: LAB_PROBE_ELF,
        nonos_id_cert_bytes: LAB_PROBE_NONOS_ID_CERT_BYTES,
        manifest_bytes: LAB_PROBE_MANIFEST_BYTES,
        attestation_trailer: LAB_PROBE_ATTESTATION_BYTES,
        target_triple: TARGET_TRIPLE,
        requested_caps: Capability::CoreExec.bit()
            | Capability::IPC.bit()
            | Capability::Memory.bit()
            | crate::capabilities::serial_debug_cap()
            | Capability::RawNetInject.bit()
            | Capability::RawNetCapture.bit(),
        debug_tag: b"[LAB-PROBE] load_elf_executable error:",
    };
    let pid = capsule_spawn::spawn_verified_with_argv(&spec, &trust_anchor, None, lab())?;
    state::set_alive(pid);
    Ok(())
}
