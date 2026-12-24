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

//! The package drive is kept on the virtio-blk instance whose serial is
//! NONOS-PACKAGES, whichever index it has; the choice of the NONOS disk, the
//! choice for the data volume, is made as before.

use super::rule::{Drives, Offer, MODELS, PACKAGES};
use super::serial_rule::{asked_order, role_named};

const ORDER: &str = include_str!("../../../../src/hardware/block_device/order.rs");
const WALK: &str = include_str!("../../../../src/hardware/block_device/boot_loop.rs");
const PASS: &str = include_str!("../../../../src/hardware/block_device/data_drive/pass.rs");

fn serial(s: &[u8]) -> [u8; 20] {
    let mut out = [0u8; 20];
    out[..s.len()].copy_from_slice(s);
    out
}

#[test]
fn a_serial_names_its_role_padded_or_not() {
    assert_eq!(role_named(&serial(b"NONOS-PACKAGES")), Some(PACKAGES));
    assert_eq!(role_named(b"NONOS-MODELS"), Some(MODELS));
    for other in
        [&b"NONOS-DATA"[..], b"NONOS-PACKAGESX", b"nonos-packages", b"", b"\0NONOS-PACKAGES"]
    {
        assert_eq!(role_named(other), None, "{}", String::from_utf8_lossy(other));
    }
}

/// The pass as pass.rs runs it, over instances given by serial and header
/// role: asked in `asked_order`, each verified header offered to `Drives`.
fn kept(instances: &[(&[u8], Option<u8>)]) -> Option<usize> {
    let named: Vec<bool> = instances.iter().map(|(s, _)| role_named(s).is_some()).collect();
    let mut drives: Drives<usize> = Drives::new();
    for i in asked_order(&named) {
        if let Some(role) = instances[i].1 {
            let _: Offer = drives.offer(role, i, 8, None);
        }
    }
    drives.get(PACKAGES).map(|(i, _)| i)
}

#[test]
fn the_instance_with_the_packages_serial_is_kept_whatever_its_index() {
    let data: &[u8] = b"NONOS-DATA";
    assert_eq!(kept(&[(data, None), (b"NONOS-PACKAGES", Some(PACKAGES))]), Some(1));
    let three = [(data, None), (b"", None), (&b"NONOS-PACKAGES"[..], Some(PACKAGES))];
    assert_eq!(kept(&three), Some(2));
    // A second packages header on a disk without the serial is the duplicate.
    let stray = [(data, Some(PACKAGES)), (&b"NONOS-PACKAGES"[..], Some(PACKAGES))];
    assert_eq!(kept(&stray), Some(1));
    // With no serial anywhere the pass keeps the first, as before.
    assert_eq!(kept(&[(b"", None), (b"", Some(PACKAGES))]), Some(1));
}

#[test]
fn the_named_disks_come_first_and_the_rest_keep_their_order() {
    let order: Vec<usize> = asked_order(&[false, true, false, true]).collect();
    assert_eq!(order, [1, 3, 0, 2]);
}

#[test]
fn the_data_volume_is_chosen_as_before() {
    let s: String = ORDER.split_whitespace().collect();
    let first = s.find(".chain([row(&VIRTIO_BLK)])").expect("the first instance");
    let later = s.find(".chain(virtio_after_first()").expect("the later instances");
    assert!(s.contains("[&USB_MSC,&NVME,&AHCI]"), "the rows before virtio-blk moved");
    assert!(first < later, "a later instance is asked before the first");
    assert!(
        WALK.contains("let groups = (0..count())"),
        "the walk for the NONOS disk changed order"
    );
    let rows = "let rows = g.rows().filter(|&b| !super::data_drive::is_data_drive(b));";
    assert!(WALK.contains(rows), "a data drive is offered");
    assert!(PASS.contains("for b in by_serial() {"), "the data drive pass is not by serial");
}
