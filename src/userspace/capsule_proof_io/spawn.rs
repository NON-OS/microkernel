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

use super::embed::{
    PROOF_IO_ATTESTATION_BYTES, PROOF_IO_ELF, PROOF_IO_MANIFEST_BYTES, PROOF_IO_NONOS_ID_CERT_BYTES,
};
use crate::capabilities::Capability;
use crate::kernel_core::process_spawn::capsule_spawn::{self, CapsuleSpecVerified};
use crate::security::nonos_id_cert::IdCertVerifyError;
use crate::security::nonos_trust_anchor::{
    decode as decode_trust_anchor, BAKED_TRUST_ANCHOR_POLICY,
};

use crate::kernel_core::process_spawn::capsule_spawn::SpawnError;

const SERVICE_NAME: &str = "proof_io";
const SERVICE_PORT: u32 = 4500;
const REPLY_INBOX: &str = "endpoint.proof_io.reply";
const REPLY_PORT: u32 = 4501;
const TARGET_TRIPLE: &str = env!("NONOS_USER_TARGET");

pub fn spawn_proof_io_capsule() -> Result<(), SpawnError> {
    let trust_anchor = decode_trust_anchor(BAKED_TRUST_ANCHOR_POLICY)
        .map_err(|_| SpawnError::NonosIdCertRejected(IdCertVerifyError::TrustAnchorPolicy))?;

    let spec = CapsuleSpecVerified {
        name: SERVICE_NAME,
        service_port: SERVICE_PORT,
        reply_inbox: REPLY_INBOX,
        reply_port: REPLY_PORT,
        elf: PROOF_IO_ELF,
        nonos_id_cert_bytes: PROOF_IO_NONOS_ID_CERT_BYTES,
        manifest_bytes: PROOF_IO_MANIFEST_BYTES,
        attestation_trailer: PROOF_IO_ATTESTATION_BYTES,
        target_triple: TARGET_TRIPLE,
        // Debug, optional in the manifest and granted only by a kernel built
        // with `capsule-serial-debug`: the one output of the proof is an MkDebug
        // line, and step three checks MkDebug refuses a bad pointer, which
        // without Debug is refused for the capability first.
        requested_caps: Capability::IPC.bit()
            | Capability::Memory.bit()
            | crate::capabilities::serial_debug_cap(),
        debug_tag: b"",
    };
    capsule_spawn::spawn_verified(&spec, &trust_anchor, None)?;
    Ok(())
}
