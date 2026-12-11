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

//! The instances of the virtio-blk driver: one per virtio-blk PCI function, `n`
//! from 0 in the order the broker lists them, each under its own name,
//! ports and reply inbox. The first is the one there always was; the others
//! are declared in the signed manifest of the capsule (Capsule.mk
//! CAPSULE_INSTANCE_ENDPOINTS) and mirrored by the capsule
//! protocol/instance.rs, which reads its index from `arg`. Pure:
//! kernel_proofs mounts this file.

/// The endpoints of one instance, the argument that tells the capsule its index,
/// what the probe log of the block layer calls its disk, and the boot log
/// prefix and lifecycle name for it.
pub struct Instance {
    pub name: &'static str,
    pub port: u32,
    pub reply_inbox: &'static str,
    pub reply_port: u32,
    pub arg: &'static str,
    pub shown: &'static str,
    pub prefix: &'static str,
    pub label: &'static str,
}

/// Instances the manifest declares endpoints for; a fifth function is not
/// driven.
pub const MAX: usize = 4;

/// 0x1_0000_0008 = 4294967304 keeps slot 8 of the per-service reply
/// numbering; 0x1_0000_00F8 to 0x1_0000_00FA (4294967544 to 4294967546) are
/// free in it.
pub const INSTANCES: [Instance; MAX] = [
    Instance {
        name: "driver.virtio_blk0",
        port: 4202,
        reply_inbox: "endpoint.4294967304",
        reply_port: 4203,
        arg: "",
        shown: "virtio-blk (driver.virtio_blk0)",
        prefix: "DRIVER-VIRTIO-BLK",
        label: "driver_virtio_blk",
    },
    Instance {
        name: "driver.virtio_blk1",
        port: 4344,
        reply_inbox: "endpoint.4294967544",
        reply_port: 4345,
        arg: "--nonos-blk-instance=1",
        shown: "virtio-blk (driver.virtio_blk1)",
        prefix: "DRIVER-VIRTIO-BLK1",
        label: "driver_virtio_blk1",
    },
    Instance {
        name: "driver.virtio_blk2",
        port: 4346,
        reply_inbox: "endpoint.4294967545",
        reply_port: 4347,
        arg: "--nonos-blk-instance=2",
        shown: "virtio-blk (driver.virtio_blk2)",
        prefix: "DRIVER-VIRTIO-BLK2",
        label: "driver_virtio_blk2",
    },
    Instance {
        name: "driver.virtio_blk3",
        port: 4348,
        reply_inbox: "endpoint.4294967546",
        reply_port: 4349,
        arg: "--nonos-blk-instance=3",
        shown: "virtio-blk (driver.virtio_blk3)",
        prefix: "DRIVER-VIRTIO-BLK3",
        label: "driver_virtio_blk3",
    },
];

/// Instance `n`, or None past the last one declared.
pub fn instance(n: usize) -> Option<&'static Instance> {
    INSTANCES.get(n)
}

/// The index of the instance registered as `name`.
pub fn index_of(name: &str) -> Option<usize> {
    INSTANCES.iter().position(|i| i.name == name)
}

/// How many instances start for `functions` virtio-blk functions: one each,
/// up to `MAX`.
pub fn count(functions: usize) -> usize {
    functions.min(MAX)
}
