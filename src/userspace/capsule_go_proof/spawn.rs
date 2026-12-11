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

//! `spawn_go_proof_capsule` starts the Go runtime proof as `go_proof` on port
//! 4552 through the verified spawn path.

use super::embed::{
    GO_PROOF_ATTESTATION_BYTES, GO_PROOF_ELF, GO_PROOF_MANIFEST_BYTES, GO_PROOF_NONOS_ID_CERT_BYTES,
};
use crate::capabilities::Capability;
use crate::kernel_core::process_spawn::capsule_spawn::{self, CapsuleSpecVerified, SpawnError};
use crate::security::nonos_id_cert::IdCertVerifyError;
use crate::security::nonos_trust_anchor::{
    decode as decode_trust_anchor, BAKED_TRUST_ANCHOR_POLICY,
};

const SERVICE_NAME: &str = "go_proof";
const SERVICE_PORT: u32 = 4552;
const REPLY_INBOX: &str = "endpoint.go_proof.reply";
const REPLY_PORT: u32 = 4553;
const TARGET_TRIPLE: &str = env!("NONOS_USER_TARGET");

pub fn spawn_go_proof_capsule() -> Result<(), SpawnError> {
    let trust_anchor = decode_trust_anchor(BAKED_TRUST_ANCHOR_POLICY)
        .map_err(|_| SpawnError::NonosIdCertRejected(IdCertVerifyError::TrustAnchorPolicy))?;

    let spec = CapsuleSpecVerified {
        name: SERVICE_NAME,
        service_port: SERVICE_PORT,
        reply_inbox: REPLY_INBOX,
        reply_port: REPLY_PORT,
        elf: GO_PROOF_ELF,
        nonos_id_cert_bytes: GO_PROOF_NONOS_ID_CERT_BYTES,
        manifest_bytes: GO_PROOF_MANIFEST_BYTES,
        attestation_trailer: GO_PROOF_ATTESTATION_BYTES,
        target_triple: TARGET_TRIPLE,
        requested_caps: Capability::CoreExec.bit()
            | Capability::Network.bit()
            | Capability::IPC.bit()
            | Capability::Memory.bit()
            | Capability::FileSystem.bit()
            | Capability::ProcessSpawn.bit()
            | crate::capabilities::serial_debug_cap(),
        debug_tag: b"",
    };
    capsule_spawn::spawn_verified(&spec, &trust_anchor, None)?;
    Ok(())
}
