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
//! `spawn_stage_reaper_capsule` starts the stage reaper as
//! `test.stage_reaper` on port 5292 through the verified spawn path, with
//! ProcessControl: a load by name is bounded by its parent (bound.rs), and
//! no test capsule may hold that right to pass on.

use super::embed::{
    REAPER_ATTESTATION_BYTES, REAPER_ELF, REAPER_MANIFEST_BYTES, REAPER_NONOS_ID_CERT_BYTES,
};
use crate::capabilities::Capability;
use crate::kernel_core::process_spawn::capsule_spawn::{self, CapsuleSpecVerified, SpawnError};
use crate::security::nonos_id_cert::IdCertVerifyError;
use crate::security::nonos_trust_anchor::{
    decode as decode_trust_anchor, BAKED_TRUST_ANCHOR_POLICY,
};

const SERVICE_NAME: &str = "test.stage_reaper";
const SERVICE_PORT: u32 = 5292;
const REPLY_INBOX: &str = "endpoint.test.stage_reaper.reply";
const REPLY_PORT: u32 = 5293;
const TARGET_TRIPLE: &str = env!("NONOS_USER_TARGET");

pub fn spawn_stage_reaper_capsule() -> Result<u32, SpawnError> {
    let trust_anchor = decode_trust_anchor(BAKED_TRUST_ANCHOR_POLICY)
        .map_err(|_| SpawnError::NonosIdCertRejected(IdCertVerifyError::TrustAnchorPolicy))?;
    let spec = CapsuleSpecVerified {
        name: SERVICE_NAME,
        service_port: SERVICE_PORT,
        reply_inbox: REPLY_INBOX,
        reply_port: REPLY_PORT,
        elf: REAPER_ELF,
        nonos_id_cert_bytes: REAPER_NONOS_ID_CERT_BYTES,
        manifest_bytes: REAPER_MANIFEST_BYTES,
        attestation_trailer: REAPER_ATTESTATION_BYTES,
        target_triple: TARGET_TRIPLE,
        // Capsule.mk: CoreExec, IPC, Memory and ProcessControl, and Debug
        // where the kernel grants serial debug, as every image with it does.
        requested_caps: Capability::CoreExec.bit()
            | Capability::IPC.bit()
            | Capability::Memory.bit()
            | crate::capabilities::serial_debug_cap()
            | Capability::ProcessControl.bit(),
        debug_tag: b"",
    };
    capsule_spawn::spawn_verified(&spec, &trust_anchor, None)
}
