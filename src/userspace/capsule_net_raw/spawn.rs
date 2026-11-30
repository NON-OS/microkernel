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

//! Spawn net.raw, a lab build's raw sockets (userland/capsule_net_raw). It
//! holds RawNetInject and RawNetCapture to light the privacy band's raw
//! network mark, checks its clients' bits itself, and reaches only the lab
//! card's driver (services/registry/held_cards.rs). The lab it serves, the
//! lab card's address and networks, comes as its arguments, from the
//! kernel's build (build_lab_nic.rs).

use super::embed::{
    NET_RAW_ATTESTATION_BYTES, NET_RAW_ELF, NET_RAW_MANIFEST_BYTES, NET_RAW_NONOS_ID_CERT_BYTES,
};
use super::lab_args::lab;
use super::state;
use crate::capabilities::Capability;
use crate::kernel_core::process_spawn::capsule_spawn::{self, CapsuleSpecVerified};
use crate::security::nonos_id_cert::IdCertVerifyError;
use crate::security::nonos_trust_anchor::{
    decode as decode_trust_anchor, BAKED_TRUST_ANCHOR_POLICY,
};

use crate::kernel_core::process_spawn::capsule_spawn::SpawnError;

const SERVICE_NAME: &str = "net.raw";
const SERVICE_PORT: u32 = 4452;
const REPLY_INBOX: &str = "endpoint.net.raw.reply";
const REPLY_PORT: u32 = 4453;
const TARGET_TRIPLE: &str = env!("NONOS_USER_TARGET");

pub fn spawn_net_raw_capsule() -> Result<(), SpawnError> {
    let trust_anchor = decode_trust_anchor(BAKED_TRUST_ANCHOR_POLICY)
        .map_err(|_| SpawnError::NonosIdCertRejected(IdCertVerifyError::TrustAnchorPolicy))?;
    let spec = CapsuleSpecVerified {
        name: SERVICE_NAME,
        service_port: SERVICE_PORT,
        reply_inbox: REPLY_INBOX,
        reply_port: REPLY_PORT,
        elf: NET_RAW_ELF,
        nonos_id_cert_bytes: NET_RAW_NONOS_ID_CERT_BYTES,
        manifest_bytes: NET_RAW_MANIFEST_BYTES,
        attestation_trailer: NET_RAW_ATTESTATION_BYTES,
        target_triple: TARGET_TRIPLE,
        // The raw bits stand only in a lab kernel: any other withholds them
        // at spawn (runner/lab_net.rs), and none spawns this capsule.
        requested_caps: Capability::CoreExec.bit()
            | Capability::IPC.bit()
            | Capability::Memory.bit()
            | crate::capabilities::serial_debug_cap()
            | Capability::RawNetInject.bit()
            | Capability::RawNetCapture.bit(),
        debug_tag: b"[NET-RAW] load_elf_executable error:",
    };
    let pid = capsule_spawn::spawn_verified_with_argv(&spec, &trust_anchor, None, lab())?;
    state::set_alive(pid);
    Ok(())
}
