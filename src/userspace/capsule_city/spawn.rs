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

use super::embed::{CITY_ATTESTATION_BYTES, CITY_ELF, CITY_MANIFEST_BYTES, CITY_NONOS_ID_CERT_BYTES};
use super::state;
use crate::capabilities::Capability;
use crate::kernel_core::process_spawn::capsule_spawn::{self, CapsuleSpecVerified, SpawnError};
use crate::security::nonos_id_cert::IdCertVerifyError;
use crate::security::nonos_trust_anchor::{
    decode as decode_trust_anchor, BAKED_TRUST_ANCHOR_POLICY,
};

const SERVICE_NAME: &str = "app.city";
const SERVICE_PORT: u32 = 5230;
const REPLY_INBOX: &str = "endpoint.app.city.reply";
const REPLY_PORT: u32 = 5231;
const TARGET_TRIPLE: &str = env!("NONOS_USER_TARGET");

/// The capabilities Capsule.mk declares: a window, its recordings on the
/// file system, and the machine read through AttestRead.
fn requested_caps() -> u64 {
    Capability::CoreExec.bit()
        | Capability::IPC.bit()
        | Capability::Memory.bit()
        | Capability::FileSystem.bit()
        | Capability::GraphicsDisplayQuery.bit()
        | Capability::GraphicsSurfaceCreate.bit()
        | Capability::AttestRead.bit()
        | crate::capabilities::serial_debug_cap()
}

pub fn spawn_city_capsule() -> Result<(), SpawnError> {
    let trust_anchor = decode_trust_anchor(BAKED_TRUST_ANCHOR_POLICY)
        .map_err(|_| SpawnError::NonosIdCertRejected(IdCertVerifyError::TrustAnchorPolicy))?;
    let spec = CapsuleSpecVerified {
        name: SERVICE_NAME,
        service_port: SERVICE_PORT,
        reply_inbox: REPLY_INBOX,
        reply_port: REPLY_PORT,
        elf: CITY_ELF,
        nonos_id_cert_bytes: CITY_NONOS_ID_CERT_BYTES,
        manifest_bytes: CITY_MANIFEST_BYTES,
        attestation_trailer: CITY_ATTESTATION_BYTES,
        target_triple: TARGET_TRIPLE,
        requested_caps: requested_caps(),
        debug_tag: b"",
    };
    let pid = capsule_spawn::spawn_verified(&spec, &trust_anchor, None)?;
    state::set_alive(pid);
    Ok(())
}
