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

//! `spawn_crypto_capsule`: decodes the baked trust anchor and launches the
//! crypto capsule from its embedded, certificate-verified image on its
//! service and reply ports with IPC and memory capabilities.

use super::client::REPLY_INBOX;
use super::embed::{
    CRYPTO_ATTESTATION_BYTES, CRYPTO_ELF, CRYPTO_MANIFEST_BYTES, CRYPTO_NONOS_ID_CERT_BYTES,
};
use super::state;
use crate::capabilities::Capability;
use crate::kernel_core::process_spawn::capsule_spawn::{self, CapsuleSpecVerified};
use crate::security::nonos_id_cert::IdCertVerifyError;
use crate::security::nonos_trust_anchor::{
    decode as decode_trust_anchor, BAKED_TRUST_ANCHOR_POLICY,
};

pub use crate::kernel_core::process_spawn::capsule_spawn::SpawnError;

const SERVICE_NAME: &str = "crypto_pool";
const SERVICE_PORT: u32 = 4102;
const REPLY_PORT: u32 = 4103;
const TARGET_TRIPLE: &str = env!("NONOS_USER_TARGET");

// CAP_CRYPTO is the caller-facing gate, not the bit of the capsule.
// The capsule needs IPC for mk_ipc_*, Memory for heap, and Crypto to
// drive the primitives it serves. Manifest is the source of truth
// at spawn time.
pub fn spawn_crypto_capsule() -> Result<(), SpawnError> {
    let trust_anchor = decode_trust_anchor(BAKED_TRUST_ANCHOR_POLICY)
        .map_err(|_| SpawnError::NonosIdCertRejected(IdCertVerifyError::TrustAnchorPolicy))?;

    let spec = CapsuleSpecVerified {
        name: SERVICE_NAME,
        service_port: SERVICE_PORT,
        reply_inbox: REPLY_INBOX,
        reply_port: REPLY_PORT,
        elf: CRYPTO_ELF,
        nonos_id_cert_bytes: CRYPTO_NONOS_ID_CERT_BYTES,
        manifest_bytes: CRYPTO_MANIFEST_BYTES,
        attestation_trailer: CRYPTO_ATTESTATION_BYTES,
        target_triple: TARGET_TRIPLE,
        requested_caps: Capability::IPC.bit() | Capability::Memory.bit(),
        debug_tag: b"[CRYPTO-DEBUG] load_elf_executable error:",
    };
    let pid = capsule_spawn::spawn_verified(&spec, &trust_anchor, None)?;
    state::set_alive(pid);
    Ok(())
}
