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

//! `spawn_spawn_proof_capsule` starts the std::process proof as `spawn_proof`
//! on port 4506 through the verified spawn path.

use super::embed::{
    SPAWN_PROOF_ATTESTATION_BYTES, SPAWN_PROOF_ELF, SPAWN_PROOF_MANIFEST_BYTES,
    SPAWN_PROOF_NONOS_ID_CERT_BYTES,
};
use crate::capabilities::Capability;
use crate::kernel_core::process_spawn::capsule_spawn::{
    spawn_verified_start, CapsuleSpecVerified, SpawnError, Start,
};
use crate::security::nonos_id_cert::IdCertVerifyError;
use crate::security::nonos_trust_anchor::{
    decode as decode_trust_anchor, BAKED_TRUST_ANCHOR_POLICY,
};
use crate::userspace::sign_holder::LocalSignHolder;

const SERVICE_NAME: &str = "spawn_proof";
const SERVICE_PORT: u32 = 4506;
const REPLY_INBOX: &str = "endpoint.spawn_proof.reply";
const REPLY_PORT: u32 = 4507;
const TARGET_TRIPLE: &str = env!("NONOS_USER_TARGET");

pub fn spawn_spawn_proof_capsule() -> Result<(), SpawnError> {
    let trust_anchor = decode_trust_anchor(BAKED_TRUST_ANCHOR_POLICY)
        .map_err(|_| SpawnError::NonosIdCertRejected(IdCertVerifyError::TrustAnchorPolicy))?;

    let spec = CapsuleSpecVerified {
        name: SERVICE_NAME,
        service_port: SERVICE_PORT,
        reply_inbox: REPLY_INBOX,
        reply_port: REPLY_PORT,
        elf: SPAWN_PROOF_ELF,
        nonos_id_cert_bytes: SPAWN_PROOF_NONOS_ID_CERT_BYTES,
        manifest_bytes: SPAWN_PROOF_MANIFEST_BYTES,
        attestation_trailer: SPAWN_PROOF_ATTESTATION_BYTES,
        target_triple: TARGET_TRIPLE,
        requested_caps: Capability::CoreExec.bit()
            | Capability::IPC.bit()
            | Capability::Memory.bit()
            | Capability::FileSystem.bit()
            | Capability::Network.bit()
            | Capability::ProcessSpawn.bit()
            // To give this boot consent and vouch for a copy of itself run
            // as a local build (userland local_build.rs).
            | Capability::EnrolDevRoot.bit()
            | Capability::LocalSign.bit()
            | crate::capabilities::serial_debug_cap(),
        debug_tag: b"",
    };
    // Its holder of LocalSign names this spawn site, which starts no tool
    // (tool_parent.rs).
    let start =
        Start { tool: None, holder: Some(LocalSignHolder::spawn_proof()), toolchains: None };
    let stdio = crate::process::stdio_route::Routes::DEFAULT;
    spawn_verified_start(&spec, &trust_anchor, None, None, None, stdio, start)?;
    Ok(())
}
