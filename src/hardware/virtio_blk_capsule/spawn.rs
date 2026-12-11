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

//! `spawn` starts virtio-blk instance `n` (instances.rs) under its own name,
//! ports and reply inbox, from the one signed ELF and manifest, verified by
//! the baked trust anchor, and marks it alive. Every instance after the first
//! is told its index in argv, so it drives the `n`th function.
//! Caps: IPC, Memory, Driver, DeviceEnum, Mmio, Irq, Dma, Pio (+ debug).

use alloc::string::String;
use alloc::vec;

use super::embed::{
    DRIVER_VIRTIO_BLK_ATTESTATION_BYTES, DRIVER_VIRTIO_BLK_ELF, DRIVER_VIRTIO_BLK_MANIFEST_BYTES,
    DRIVER_VIRTIO_BLK_NONOS_ID_CERT_BYTES,
};
use super::instances::{index_of, instance, MAX};
use super::state;
use crate::capabilities::Capability;
use crate::kernel_core::process_spawn::capsule_spawn::{self, CapsuleSpecVerified};
use crate::security::nonos_id_cert::IdCertVerifyError;
use crate::security::nonos_trust_anchor::{
    decode as decode_trust_anchor, BAKED_TRUST_ANCHOR_POLICY,
};

pub use crate::kernel_core::process_spawn::capsule_spawn::SpawnError;

/// The name of the first instance, the one the driver had before instances.
const SERVICE_NAME: &str = "driver.virtio_blk0";
const TARGET_TRIPLE: &str = env!("NONOS_USER_TARGET");

/// The start of each instance, as the boot plan and the supervisor hold it.
pub const SPAWNS: [fn() -> Result<(), SpawnError>; MAX] =
    [spawn_driver_virtio_blk_capsule, || spawn(1), || spawn(2), || spawn(3)];

/// The first instance.
pub fn spawn_driver_virtio_blk_capsule() -> Result<(), SpawnError> {
    spawn(index_of(SERVICE_NAME).unwrap_or(0))
}

fn spawn(n: usize) -> Result<(), SpawnError> {
    // Past the declared instances no endpoint is free to register.
    let Some(at) = instance(n) else {
        return Err(SpawnError::EndpointCollision);
    };
    let trust_anchor = decode_trust_anchor(BAKED_TRUST_ANCHOR_POLICY)
        .map_err(|_| SpawnError::NonosIdCertRejected(IdCertVerifyError::TrustAnchorPolicy))?;

    let spec = CapsuleSpecVerified {
        name: at.name,
        service_port: at.port,
        reply_inbox: at.reply_inbox,
        reply_port: at.reply_port,
        elf: DRIVER_VIRTIO_BLK_ELF,
        nonos_id_cert_bytes: DRIVER_VIRTIO_BLK_NONOS_ID_CERT_BYTES,
        manifest_bytes: DRIVER_VIRTIO_BLK_MANIFEST_BYTES,
        attestation_trailer: DRIVER_VIRTIO_BLK_ATTESTATION_BYTES,
        target_triple: TARGET_TRIPLE,
        requested_caps: Capability::IPC.bit()
            | Capability::Memory.bit()
            | crate::capabilities::serial_debug_cap()
            | Capability::Driver.bit()
            | Capability::DeviceEnum.bit()
            | Capability::Mmio.bit()
            | Capability::Irq.bit()
            | Capability::Dma.bit()
            | Capability::Pio.bit(),
        debug_tag: b"[DRIVER-VIRTIO-BLK] load_elf_executable error:",
    };
    // The first instance is spawned as it always was, with no argv; the
    // capsule reads no index as 0.
    let pid = if at.arg.is_empty() {
        capsule_spawn::spawn_verified(&spec, &trust_anchor, None)?
    } else {
        let argv = vec![String::from(at.arg)];
        capsule_spawn::spawn_verified_with_argv(&spec, &trust_anchor, None, argv)?
    };
    state::set_alive(n, pid);
    Ok(())
}
