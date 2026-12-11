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

//! `spawn_driver_vmbus_capsule` spawns `driver.vmbus0`
//! on port 4302, verified by the baked trust anchor; marks it alive.
//! Caps: IPC, Memory, Driver, DeviceEnum, Dma, serial debug if built.

use super::embed::{
    DRIVER_VMBUS_ATTESTATION_BYTES, DRIVER_VMBUS_ELF, DRIVER_VMBUS_MANIFEST_BYTES,
    DRIVER_VMBUS_NONOS_ID_CERT_BYTES,
};
use super::state;
use crate::capabilities::Capability;
use crate::kernel_core::process_spawn::capsule_spawn::{self, CapsuleSpecVerified};
use crate::security::nonos_id_cert::IdCertVerifyError;
use crate::security::nonos_trust_anchor::{
    decode as decode_trust_anchor, BAKED_TRUST_ANCHOR_POLICY,
};

pub use crate::kernel_core::process_spawn::capsule_spawn::SpawnError;

const SERVICE_NAME: &str = "driver.vmbus0";
const SERVICE_PORT: u32 = 4302;
const REPLY_INBOX: &str = "endpoint.4294967366";
const REPLY_PORT: u32 = 4303;
const TARGET_TRIPLE: &str = env!("NONOS_USER_TARGET");

pub fn spawn_driver_vmbus_capsule() -> Result<(), SpawnError> {
    let trust_anchor = decode_trust_anchor(BAKED_TRUST_ANCHOR_POLICY)
        .map_err(|_| SpawnError::NonosIdCertRejected(IdCertVerifyError::TrustAnchorPolicy))?;

    let spec = CapsuleSpecVerified {
        name: SERVICE_NAME,
        service_port: SERVICE_PORT,
        reply_inbox: REPLY_INBOX,
        reply_port: REPLY_PORT,
        elf: DRIVER_VMBUS_ELF,
        nonos_id_cert_bytes: DRIVER_VMBUS_NONOS_ID_CERT_BYTES,
        manifest_bytes: DRIVER_VMBUS_MANIFEST_BYTES,
        attestation_trailer: DRIVER_VMBUS_ATTESTATION_BYTES,
        target_triple: TARGET_TRIPLE,
        // Driver for the VMBus root claim and the SynIC calls, DeviceEnum
        // to find it, Dma for the pages of the contact; no Mmio, Pio or Irq.
        requested_caps: Capability::IPC.bit()
            | Capability::Memory.bit()
            | Capability::Driver.bit()
            | Capability::DeviceEnum.bit()
            | Capability::Dma.bit()
            | crate::capabilities::serial_debug_cap(),
        debug_tag: b"[DRIVER-VMBUS] load_elf_executable error:",
    };
    let pid = capsule_spawn::spawn_verified(&spec, &trust_anchor, None)?;
    state::set_alive(pid);
    Ok(())
}
