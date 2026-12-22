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

//! `spawn_settings_capsule` starts the settings app as `app.settings` on port
//! 4728 through the verified spawn path; `spawn_settings_instance` opens one
//! of 2 extra windows.

use super::embed::{
    SETTINGS_ATTESTATION_BYTES, SETTINGS_ELF, SETTINGS_MANIFEST_BYTES, SETTINGS_NONOS_ID_CERT_BYTES,
};
use super::state;
use crate::capabilities::Capability;
use crate::kernel_core::process_spawn::capsule_spawn::{
    self, spawn_next_instance, CapsuleSpecVerified, InstanceEndpoint, InstanceSpawn,
};
use crate::security::nonos_id_cert::IdCertVerifyError;
use crate::security::nonos_trust_anchor::{
    decode as decode_trust_anchor, BAKED_TRUST_ANCHOR_POLICY,
};

use crate::kernel_core::process_spawn::capsule_spawn::SpawnError;

const SERVICE_NAME: &str = "app.settings";
const SERVICE_PORT: u32 = 4728;
const REPLY_INBOX: &str = "endpoint.app.settings.reply";
const REPLY_PORT: u32 = 4729;
const TARGET_TRIPLE: &str = env!("NONOS_USER_TARGET");
/// Crypto derives the TPM key that seals saved Wi-Fi networks, and
/// FileSystem reads and keeps them through vfs; Network asks
/// net.dhcp.client for the lease and DeviceEnum lists the devices, as the
/// manifest says.
const SETTINGS_CAPS: u64 = Capability::CoreExec.bit()
    | Capability::Network.bit()
    | Capability::IPC.bit()
    | Capability::Memory.bit()
    | Capability::Crypto.bit()
    | Capability::FileSystem.bit()
    | Capability::GraphicsDisplayQuery.bit()
    | Capability::GraphicsSurfaceCreate.bit()
    | Capability::DeviceEnum.bit();

// Extra window endpoints, each declared in the signed manifest. Ordered, so the
// lowest-numbered free one is taken.
const SETTINGS_INSTANCES: &[InstanceEndpoint] = &[
    InstanceEndpoint {
        name: "app.settings.1",
        port: 4834,
        reply_inbox: "endpoint.app.settings.1.reply",
        reply_port: 4835,
    },
    InstanceEndpoint {
        name: "app.settings.2",
        port: 4836,
        reply_inbox: "endpoint.app.settings.2.reply",
        reply_port: 4837,
    },
];

// Spawn the next free settings window on demand. Same signed artifacts as boot,
// a fresh pid, and thus its own compositor window.
pub fn spawn_settings_instance() -> Result<u32, SpawnError> {
    spawn_next_instance(&InstanceSpawn {
        elf: SETTINGS_ELF,
        cert: SETTINGS_NONOS_ID_CERT_BYTES,
        manifest: SETTINGS_MANIFEST_BYTES,
        attestation: SETTINGS_ATTESTATION_BYTES,
        target_triple: TARGET_TRIPLE,
        requested_caps: SETTINGS_CAPS | crate::capabilities::serial_debug_cap(),
        instances: SETTINGS_INSTANCES,
        debug_tag: b"[SETTINGS-INSTANCE] elf error:",
    })
}

pub fn spawn_settings_capsule() -> Result<(), SpawnError> {
    let trust_anchor = decode_trust_anchor(BAKED_TRUST_ANCHOR_POLICY)
        .map_err(|_| SpawnError::NonosIdCertRejected(IdCertVerifyError::TrustAnchorPolicy))?;
    let spec = CapsuleSpecVerified {
        name: SERVICE_NAME,
        service_port: SERVICE_PORT,
        reply_inbox: REPLY_INBOX,
        reply_port: REPLY_PORT,
        elf: SETTINGS_ELF,
        nonos_id_cert_bytes: SETTINGS_NONOS_ID_CERT_BYTES,
        manifest_bytes: SETTINGS_MANIFEST_BYTES,
        attestation_trailer: SETTINGS_ATTESTATION_BYTES,
        target_triple: TARGET_TRIPLE,
        requested_caps: SETTINGS_CAPS | crate::capabilities::serial_debug_cap(),
        debug_tag: b"",
    };
    let pid = capsule_spawn::spawn_verified(&spec, &trust_anchor, None)?;
    state::set_alive(pid);
    Ok(())
}
