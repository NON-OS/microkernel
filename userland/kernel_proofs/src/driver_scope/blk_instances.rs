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

//! One virtio-blk instance per function: each has its own name, ports and
//! reply inbox, a scope row that admits a virtio-blk function and nothing
//! else, and endpoints the capsule manifest declares.

use super::host_rows::pci;
use super::instances::{count, index_of, instance, INSTANCES, MAX};
use super::scope::{admits, row};

const DISK: (u8, u8, u8) = (0x01, 0x00, 0x00);
const MK: &str = include_str!("../../../capsule_driver_virtio_blk/Capsule.mk");
const SPAWN: &str = include_str!("../../../../src/hardware/virtio_blk_capsule/spawn.rs");
const CAPSULE: &str = include_str!("../../../capsule_driver_virtio_blk/src/protocol/instance.rs");

#[test]
fn instances_zero_one_and_two_are_named_by_index() {
    for n in 0..3 {
        let at = instance(n).expect("declared");
        assert_eq!(at.name, format!("driver.virtio_blk{n}"));
        assert_eq!(index_of(at.name), Some(n));
    }
    let ports: Vec<(u32, u32)> = INSTANCES.iter().map(|i| (i.port, i.reply_port)).collect();
    assert_eq!(&ports[..3], [(4202, 4203), (4344, 4345), (4346, 4347)]);
    assert_eq!(instance(0).map(|i| (i.reply_inbox, i.arg)), Some(("endpoint.4294967304", "")));
    assert_eq!(instance(1).map(|i| i.arg), Some("--nonos-blk-instance=1"));
    let shown = instance(1).map(|i| (i.shown, i.prefix, i.label));
    assert_eq!(
        shown,
        Some(("virtio-blk (driver.virtio_blk1)", "DRIVER-VIRTIO-BLK1", "driver_virtio_blk1"))
    );
    assert!(instance(MAX).is_none());
}

#[test]
fn one_instance_per_function_up_to_the_declared_ones() {
    assert_eq!([count(0), count(1), count(2), count(3), count(9)], [0, 1, 2, 3, MAX]);
}

#[test]
fn each_instance_has_a_row_for_virtio_blk_alone() {
    for at in &INSTANCES {
        assert!(row(at.name).is_some(), "{} has no row", at.name);
        assert!(admits(at.name, &pci(0x1AF4, 0x1001, DISK)), "{} transitional", at.name);
        assert!(admits(at.name, &pci(0x1AF4, 0x1042, DISK)), "{} modern", at.name);
        assert!(!admits(at.name, &pci(0x1AF4, 0x1041, (2, 0, 0))), "{} took virtio-net", at.name);
    }
    assert!(row("driver.virtio_blk4").is_none(), "no row past the declared instances");
}

#[test]
fn the_kernel_the_capsule_and_the_manifest_agree_on_every_instance() {
    assert!(SPAWN.contains(&format!("const SERVICE_NAME: &str = \"{}\";", INSTANCES[0].name)));
    for at in &INSTANCES {
        assert!(CAPSULE.contains(&format!("\"{}\"", at.name)), "{} not in the capsule", at.name);
        let n: u64 = at.reply_inbox["endpoint.".len()..].parse().expect("numbered");
        let hex = format!("0x1_0000_{:04X}", n - (1 << 32));
        let held =
            CAPSULE.contains(&hex) || (n == 0x1_0000_0008 && CAPSULE.contains("KERNEL_REPLY"));
        assert!(held, "{} answers on {hex} in the capsule", at.name);
        assert!(MK.contains(&format!("service:{}:{}", at.port, at.name)), "{}", at.name);
        assert!(MK.contains(&format!("reply:{}:{}", at.reply_port, at.reply_inbox)), "{}", at.name);
    }
}
