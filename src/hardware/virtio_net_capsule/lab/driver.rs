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
//! The lab card's driver, spawned, and its liveness (lab.rs).

use super::super::embed::{
    DRIVER_VIRTIO_NET_ATTESTATION_BYTES, DRIVER_VIRTIO_NET_ELF, DRIVER_VIRTIO_NET_MANIFEST_BYTES,
    DRIVER_VIRTIO_NET_NONOS_ID_CERT_BYTES,
};
use super::location::location;
use crate::capabilities::Capability;
use crate::kernel_core::process_spawn::capsule_spawn::{self, CapsuleSpecVerified, SpawnError};
use crate::security::nonos_id_cert::IdCertVerifyError;
use crate::security::nonos_trust_anchor::{
    decode as decode_trust_anchor, BAKED_TRUST_ANCHOR_POLICY,
};
use crate::services::lifecycle::CapsuleState;

const SERVICE_NAME: &str = "driver.virtio_net1";
const SERVICE_PORT: u32 = 4262;
const REPLY_INBOX: &str = "endpoint.driver.virtio_net1.reply";
const REPLY_PORT: u32 = 4263;
const TARGET_TRIPLE: &str = env!("NONOS_USER_TARGET");

static STATE: CapsuleState = CapsuleState::new();

pub fn spawn_driver_virtio_net_lab_capsule() -> Result<(), SpawnError> {
    // A lab boot says which lab it serves, on the line the boot is read from.
    let (seg, bus, dev, func) = crate::hardware::broker::lab_nic::LAB_NIC;
    let mut l = crate::sys::serial::Line::new();
    l.str(b"[LAB] card ").str(&location(seg, bus, dev, func));
    l.str(b" address ").str(crate::hardware::broker::lab_nic::LAB_ADDR.as_bytes());
    l.str(b" networks ").str(crate::hardware::broker::lab_nic::LAB_NETS.as_bytes()).end();
    let trust_anchor = decode_trust_anchor(BAKED_TRUST_ANCHOR_POLICY)
        .map_err(|_| SpawnError::NonosIdCertRejected(IdCertVerifyError::TrustAnchorPolicy))?;
    let spec = CapsuleSpecVerified {
        name: SERVICE_NAME,
        service_port: SERVICE_PORT,
        reply_inbox: REPLY_INBOX,
        reply_port: REPLY_PORT,
        elf: DRIVER_VIRTIO_NET_ELF,
        nonos_id_cert_bytes: DRIVER_VIRTIO_NET_NONOS_ID_CERT_BYTES,
        manifest_bytes: DRIVER_VIRTIO_NET_MANIFEST_BYTES,
        attestation_trailer: DRIVER_VIRTIO_NET_ATTESTATION_BYTES,
        target_triple: TARGET_TRIPLE,
        requested_caps: Capability::IPC.bit()
            | Capability::Memory.bit()
            | crate::capabilities::serial_debug_cap()
            | Capability::Driver.bit()
            | Capability::DeviceEnum.bit()
            | Capability::Mmio.bit()
            | Capability::Dma.bit()
            | Capability::Pio.bit(),
        debug_tag: b"[DRIVER-VIRTIO-NET-LAB] load_elf_executable error:",
    };
    let pid = capsule_spawn::spawn_verified(&spec, &trust_anchor, None)?;
    STATE.set_alive(pid);
    Ok(())
}

pub fn lab_state() -> &'static CapsuleState {
    &STATE
}
