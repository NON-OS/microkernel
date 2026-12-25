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

//! Spawn the drive service (userland/capsule_drives) with exactly the
//! capabilities its Capsule.mk declares: IPC and Memory. It holds no right
//! to a stick, and makes no stick call (its src/kernel_stick.rs).

use super::embed::{
    DRIVES_ATTESTATION_BYTES, DRIVES_ELF, DRIVES_MANIFEST_BYTES, DRIVES_NONOS_ID_CERT_BYTES,
};
use super::state;
use crate::capabilities::Capability;
use crate::kernel_core::process_spawn::capsule_spawn::{self, CapsuleSpecVerified, SpawnError};
use crate::security::nonos_id_cert::IdCertVerifyError;
use crate::security::nonos_trust_anchor::{
    decode as decode_trust_anchor, BAKED_TRUST_ANCHOR_POLICY,
};

const SERVICE_NAME: &str = "drives";
const SERVICE_PORT: u32 = 4456;
const REPLY_INBOX: &str = "endpoint.drives.reply";
const REPLY_PORT: u32 = 4457;
const TARGET_TRIPLE: &str = env!("NONOS_USER_TARGET");

fn requested_caps() -> u64 {
    Capability::IPC.bit() | Capability::Memory.bit()
}

pub fn spawn_drives_capsule() -> Result<(), SpawnError> {
    let trust_anchor = decode_trust_anchor(BAKED_TRUST_ANCHOR_POLICY)
        .map_err(|_| SpawnError::NonosIdCertRejected(IdCertVerifyError::TrustAnchorPolicy))?;
    let spec = CapsuleSpecVerified {
        name: SERVICE_NAME,
        service_port: SERVICE_PORT,
        reply_inbox: REPLY_INBOX,
        reply_port: REPLY_PORT,
        elf: DRIVES_ELF,
        nonos_id_cert_bytes: DRIVES_NONOS_ID_CERT_BYTES,
        manifest_bytes: DRIVES_MANIFEST_BYTES,
        attestation_trailer: DRIVES_ATTESTATION_BYTES,
        target_triple: TARGET_TRIPLE,
        requested_caps: requested_caps(),
        debug_tag: b"",
    };
    let pid = capsule_spawn::spawn_verified(&spec, &trust_anchor, None)?;
    state::set_alive(pid);
    Ok(())
}
