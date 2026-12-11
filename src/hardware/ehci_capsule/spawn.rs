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

//! `spawn_driver_ehci_capsule`: checks the EHCI USB host driver capsule
//! against the baked trust anchor and starts it as `driver.ehci0` on port
//! 4512, asking for IPC, Memory, DeviceEnum, Driver, Mmio and Dma.

use super::embed::{
    DRIVER_EHCI_ATTESTATION_BYTES, DRIVER_EHCI_ELF, DRIVER_EHCI_MANIFEST_BYTES,
    DRIVER_EHCI_NONOS_ID_CERT_BYTES,
};
use super::state;
use crate::capabilities::Capability;
use crate::kernel_core::process_spawn::capsule_spawn::{self, CapsuleSpecVerified};
use crate::security::nonos_id_cert::IdCertVerifyError;
use crate::security::nonos_trust_anchor::{
    decode as decode_trust_anchor, BAKED_TRUST_ANCHOR_POLICY,
};

pub use crate::kernel_core::process_spawn::capsule_spawn::SpawnError;

const SERVICE_NAME: &str = "driver.ehci0";
const SERVICE_PORT: u32 = 4512;
const REPLY_INBOX: &str = "endpoint.4294967397";
const REPLY_PORT: u32 = 4513;
const TARGET_TRIPLE: &str = env!("NONOS_USER_TARGET");

pub fn spawn_driver_ehci_capsule() -> Result<(), SpawnError> {
    let trust_anchor = decode_trust_anchor(BAKED_TRUST_ANCHOR_POLICY)
        .map_err(|_| SpawnError::NonosIdCertRejected(IdCertVerifyError::TrustAnchorPolicy))?;
    let spec = CapsuleSpecVerified {
        name: SERVICE_NAME,
        service_port: SERVICE_PORT,
        reply_inbox: REPLY_INBOX,
        reply_port: REPLY_PORT,
        elf: DRIVER_EHCI_ELF,
        nonos_id_cert_bytes: DRIVER_EHCI_NONOS_ID_CERT_BYTES,
        manifest_bytes: DRIVER_EHCI_MANIFEST_BYTES,
        attestation_trailer: DRIVER_EHCI_ATTESTATION_BYTES,
        target_triple: TARGET_TRIPLE,
        // The controller is polled through its registers and reads its
        // schedule from one DMA region: no port I/O or IRQ.
        requested_caps: Capability::IPC.bit()
            | Capability::Memory.bit()
            | Capability::DeviceEnum.bit()
            | Capability::Driver.bit()
            | Capability::Mmio.bit()
            | Capability::Dma.bit()
            | crate::capabilities::serial_debug_cap(),
        debug_tag: b"",
    };
    let pid = capsule_spawn::spawn_verified(&spec, &trust_anchor, None)?;
    state::set_alive(pid);
    Ok(())
}
