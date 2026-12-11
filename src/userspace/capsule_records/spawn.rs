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

//! Spawn records.probe (userland/capsule_records) with exactly the
//! capabilities its Capsule.mk declares, Debug only where a build with
//! capsule-serial-debug grants it: its figures are serial lines.

use super::embed::{
    RECORDS_ATTESTATION_BYTES, RECORDS_ELF, RECORDS_MANIFEST_BYTES, RECORDS_NONOS_ID_CERT_BYTES,
};
use super::state;
use crate::capabilities::Capability;
use crate::kernel_core::process_spawn::capsule_spawn::{self, CapsuleSpecVerified, SpawnError};
use crate::security::nonos_id_cert::IdCertVerifyError;
use crate::security::nonos_trust_anchor::{
    decode as decode_trust_anchor, BAKED_TRUST_ANCHOR_POLICY,
};

const SERVICE_NAME: &str = "records.probe";
const SERVICE_PORT: u32 = 5238;
const REPLY_INBOX: &str = "endpoint.records.probe.reply";
const REPLY_PORT: u32 = 5239;
const TARGET_TRIPLE: &str = env!("NONOS_USER_TARGET");

/// Its sockets through net.sockets, and its file on the data volume.
fn requested_caps() -> u64 {
    Capability::Network.bit()
        | Capability::IPC.bit()
        | Capability::Memory.bit()
        | Capability::FileSystem.bit()
        | Capability::StreamImport.bit()
        | crate::capabilities::serial_debug_cap()
}

pub fn spawn_records_capsule() -> Result<(), SpawnError> {
    let trust_anchor = decode_trust_anchor(BAKED_TRUST_ANCHOR_POLICY)
        .map_err(|_| SpawnError::NonosIdCertRejected(IdCertVerifyError::TrustAnchorPolicy))?;
    let spec = CapsuleSpecVerified {
        name: SERVICE_NAME,
        service_port: SERVICE_PORT,
        reply_inbox: REPLY_INBOX,
        reply_port: REPLY_PORT,
        elf: RECORDS_ELF,
        nonos_id_cert_bytes: RECORDS_NONOS_ID_CERT_BYTES,
        manifest_bytes: RECORDS_MANIFEST_BYTES,
        attestation_trailer: RECORDS_ATTESTATION_BYTES,
        target_triple: TARGET_TRIPLE,
        requested_caps: requested_caps(),
        debug_tag: b"[RECORDS] load_elf_executable error:",
    };
    let pid = capsule_spawn::spawn_verified(&spec, &trust_anchor, None)?;
    state::set_alive(pid);
    Ok(())
}
