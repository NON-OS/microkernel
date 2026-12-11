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

//! `spawn_ripgrep_capsule` starts the ripgrep tool as `tool.ripgrep` on port
//! 4820 through the verified spawn path.

use super::embed::{
    RIPGREP_ATTESTATION_BYTES, RIPGREP_ELF, RIPGREP_MANIFEST_BYTES, RIPGREP_NONOS_ID_CERT_BYTES,
};
use crate::capabilities::Capability;
use crate::kernel_core::process_spawn::capsule_spawn::{self, CapsuleSpecVerified, SpawnError};
use crate::security::nonos_id_cert::IdCertVerifyError;
use crate::security::nonos_trust_anchor::{
    decode as decode_trust_anchor, BAKED_TRUST_ANCHOR_POLICY,
};

const SERVICE_NAME: &str = "tool.ripgrep";
const SERVICE_PORT: u32 = 4820;
const REPLY_INBOX: &str = "endpoint.tool.ripgrep.reply";
const REPLY_PORT: u32 = 4821;
const TARGET_TRIPLE: &str = env!("NONOS_USER_TARGET");

pub fn spawn_ripgrep_capsule() -> Result<(), SpawnError> {
    let trust_anchor = decode_trust_anchor(BAKED_TRUST_ANCHOR_POLICY)
        .map_err(|_| SpawnError::NonosIdCertRejected(IdCertVerifyError::TrustAnchorPolicy))?;

    let spec = CapsuleSpecVerified {
        name: SERVICE_NAME,
        service_port: SERVICE_PORT,
        reply_inbox: REPLY_INBOX,
        reply_port: REPLY_PORT,
        elf: RIPGREP_ELF,
        nonos_id_cert_bytes: RIPGREP_NONOS_ID_CERT_BYTES,
        manifest_bytes: RIPGREP_MANIFEST_BYTES,
        attestation_trailer: RIPGREP_ATTESTATION_BYTES,
        target_triple: TARGET_TRIPLE,
        // The crates.io tool sandbox, as SANDBOX_CAPS is for the generated
        // tools: FileSystem lets it open the files it is given through vfs.
        requested_caps: Capability::CoreExec.bit()
            | Capability::IPC.bit()
            | Capability::Memory.bit()
            | Capability::FileSystem.bit(),
        debug_tag: b"",
    };
    capsule_spawn::spawn_verified(&spec, &trust_anchor, None)?;
    Ok(())
}
