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

//! The box started for its caller: the one verified path, from the box's
//! own signed manifest, holding the box's own rights.

use alloc::string::String;
use alloc::vec::Vec;

use super::embed::{BOX_ATTESTATION_BYTES, BOX_ELF, BOX_MANIFEST_BYTES, BOX_NONOS_ID_CERT_BYTES};
use crate::capabilities::Capability;
use crate::kernel_core::process_spawn::capsule_spawn::{self, CapsuleSpecVerified, SpawnError};
use crate::security::nonos_id_cert::IdCertVerifyError;
use crate::security::nonos_trust_anchor::{
    decode as decode_trust_anchor, BAKED_TRUST_ANCHOR_POLICY,
};

const SERVICE_NAME: &str = "app.linux.box";
const SERVICE_PORT: u32 = 5016;
const REPLY_INBOX: &str = "endpoint.app.linux.box.reply";
const REPLY_PORT: u32 = 5017;

/// The rights Capsule.mk declares, and no more: the guest made and answered
/// (ForeignExec), the store and the run's private folders (FileSystem),
/// getrandom (Crypto). No Network, StoreWrite or graphics.
pub const BOX_CAPS: u64 = Capability::CoreExec.bit()
    | Capability::IPC.bit()
    | Capability::Memory.bit()
    | Capability::Crypto.bit()
    | Capability::FileSystem.bit()
    | Capability::ForeignExec.bit();

/// The box, parented to the caller, holding `argv` from its first
/// instruction: `linux --box <box> <program> ...` (box_words.rs).
pub fn spawn_box(argv: Vec<String>) -> Result<u32, SpawnError> {
    let trust_anchor = decode_trust_anchor(BAKED_TRUST_ANCHOR_POLICY)
        .map_err(|_| SpawnError::NonosIdCertRejected(IdCertVerifyError::TrustAnchorPolicy))?;
    let spec = CapsuleSpecVerified {
        name: SERVICE_NAME,
        service_port: SERVICE_PORT,
        reply_inbox: REPLY_INBOX,
        reply_port: REPLY_PORT,
        elf: BOX_ELF,
        nonos_id_cert_bytes: BOX_NONOS_ID_CERT_BYTES,
        manifest_bytes: BOX_MANIFEST_BYTES,
        attestation_trailer: BOX_ATTESTATION_BYTES,
        target_triple: env!("NONOS_USER_TARGET"),
        requested_caps: BOX_CAPS | crate::capabilities::serial_debug_cap(),
        debug_tag: b"[LINUX-BOX] elf error:",
    };
    capsule_spawn::spawn_verified_with_argv(&spec, &trust_anchor, None, argv)
}
