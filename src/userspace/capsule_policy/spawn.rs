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

//! `spawn_policy_capsule` starts the policy service as `policy` on port 4108
//! through the verified spawn path.

use super::embed::{
    POLICY_ATTESTATION_BYTES, POLICY_ELF, POLICY_MANIFEST_BYTES, POLICY_NONOS_ID_CERT_BYTES,
};
use super::state;
use crate::capabilities::Capability;
use crate::kernel_core::process_spawn::capsule_spawn::{self, CapsuleSpecVerified, SpawnError};
use crate::security::nonos_id_cert::IdCertVerifyError;
use crate::security::nonos_trust_anchor::{
    decode as decode_trust_anchor, BAKED_TRUST_ANCHOR_POLICY,
};

const SERVICE_NAME: &str = "policy";
const SERVICE_PORT: u32 = 4108;
const REPLY_INBOX: &str = "endpoint.policy.reply";
const REPLY_PORT: u32 = 4109;
const TARGET_TRIPLE: &str = env!("NONOS_USER_TARGET");
/// CoreExec | IPC | Memory | FileSystem | PolicyPush: FileSystem because kept
/// settings are restored through vfs, which serves only a holder of it;
/// PolicyPush for AdminPolicyPush, its one call into the policy of the kernel.
const REQUIRED_CAPS: u64 = Capability::CoreExec.bit()
    | Capability::IPC.bit()
    | Capability::Memory.bit()
    | Capability::FileSystem.bit()
    | Capability::PolicyPush.bit();
/// The optional Debug of the manifest, for the "[POLICY]" lines; 0 unless the
/// kernel is built with capsule-serial-debug.
const GRANTED_CAPS: u64 = REQUIRED_CAPS | crate::capabilities::serial_debug_cap();

pub fn spawn_policy_capsule() -> Result<(), SpawnError> {
    let trust_anchor = decode_trust_anchor(BAKED_TRUST_ANCHOR_POLICY)
        .map_err(|_| SpawnError::NonosIdCertRejected(IdCertVerifyError::TrustAnchorPolicy))?;
    let spec = CapsuleSpecVerified {
        name: SERVICE_NAME,
        service_port: SERVICE_PORT,
        reply_inbox: REPLY_INBOX,
        reply_port: REPLY_PORT,
        elf: POLICY_ELF,
        nonos_id_cert_bytes: POLICY_NONOS_ID_CERT_BYTES,
        manifest_bytes: POLICY_MANIFEST_BYTES,
        attestation_trailer: POLICY_ATTESTATION_BYTES,
        target_triple: TARGET_TRIPLE,
        requested_caps: GRANTED_CAPS,
        debug_tag: b"",
    };
    let pid = capsule_spawn::spawn_verified(&spec, &trust_anchor, None)?;
    state::set_alive(pid);
    Ok(())
}
