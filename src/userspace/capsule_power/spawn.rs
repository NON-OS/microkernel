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

//! `spawn_power_capsule` starts the `power` service on port 4448 with IPC,
//! Memory and `PowerControl` for shutdown and reboot, and registers its pid
//! with `power_off`.

use super::embed::{
    POWER_ATTESTATION_BYTES, POWER_ELF, POWER_MANIFEST_BYTES, POWER_NONOS_ID_CERT_BYTES,
};
use super::state;
use crate::capabilities::Capability;
use crate::kernel_core::process_spawn::capsule_spawn::{self, CapsuleSpecVerified};
use crate::security::nonos_id_cert::IdCertVerifyError;
use crate::security::nonos_trust_anchor::{
    decode as decode_trust_anchor, BAKED_TRUST_ANCHOR_POLICY,
};

use crate::kernel_core::process_spawn::capsule_spawn::SpawnError;

const SERVICE_NAME: &str = "power";
const SERVICE_PORT: u32 = 4448;
const REPLY_INBOX: &str = "endpoint.power.reply";
const REPLY_PORT: u32 = 4449;
const TARGET_TRIPLE: &str = env!("NONOS_USER_TARGET");
/// IPC | Memory | PowerControl: PowerControl for AdminShutdown and AdminReboot.
const REQUIRED_CAPS: u64 =
    Capability::IPC.bit() | Capability::Memory.bit() | Capability::PowerControl.bit();

pub fn spawn_power_capsule() -> Result<(), SpawnError> {
    let trust_anchor = decode_trust_anchor(BAKED_TRUST_ANCHOR_POLICY)
        .map_err(|_| SpawnError::NonosIdCertRejected(IdCertVerifyError::TrustAnchorPolicy))?;
    let spec = CapsuleSpecVerified {
        name: SERVICE_NAME,
        service_port: SERVICE_PORT,
        reply_inbox: REPLY_INBOX,
        reply_port: REPLY_PORT,
        elf: POWER_ELF,
        nonos_id_cert_bytes: POWER_NONOS_ID_CERT_BYTES,
        manifest_bytes: POWER_MANIFEST_BYTES,
        attestation_trailer: POWER_ATTESTATION_BYTES,
        target_triple: TARGET_TRIPLE,
        requested_caps: REQUIRED_CAPS,
        debug_tag: b"",
    };
    let pid = capsule_spawn::spawn_verified(&spec, &trust_anchor, None)?;
    super::power_off::register(pid);
    state::set_alive(pid);
    Ok(())
}
