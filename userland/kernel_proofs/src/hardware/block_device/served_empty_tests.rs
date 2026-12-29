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
//! An empty disk controller in the census: driver.ahci0 on a machine whose
//! SATA ports hold no disk brings the controller up, finds nothing behind
//! it to serve and leaves with status 3. The census counted the controller
//! by its claim alone, so once the driver left it said storage missing,
//! and the boot red. Now a storage device whose driver left so counts with
//! those that came up.

use super::program_rule::same_program;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{ROOT}/{path}")).expect(path)
}

#[test]
fn a_group_stands_for_the_program_its_instances_run() {
    for (service, program) in [
        ("driver.ahci0", "driver_ahci"),
        ("driver.nvme0", "driver_nvme"),
        ("driver.sdhci0", "driver_sdhci"),
        ("driver.virtio_blk1", "driver_virtio_blk"),
        ("driver.usb_msc0", "driver_usb_msc"),
    ] {
        assert!(same_program(service, program), "{service}");
    }
    assert!(!same_program("driver.ahci0", "driver_nvme"));
    assert!(!same_program("driver.ahci", "driver_ahci"), "no instance number");
    assert!(!same_program("driver.ahci10x", "driver_ahci"));
    assert!(!same_program("driver_ahci0", "driver.ahci"), "the dot is on the group side");
    assert!(!same_program("driver.virtio_blk0", "driver_virtio"), "a longer name is another");
}

#[test]
fn a_controller_its_driver_found_empty_is_not_missing() {
    let gather = read("src/hardware/boot_census/gather.rs");
    let held = gather.find("let held = claimed(rec.device_id);").expect("the claim");
    let empty = gather
        .find("let held = held || (class == Some(Class::Storage) && served_empty(family));")
        .expect("an empty controller counts");
    let count = gather.find("add(c, family, held);").expect("the count");
    assert!(held < empty && empty < count);
    assert!(gather
        .contains("family_driver(family).is_some_and(crate::hardware::block_device::left_empty)"));
    let left = read("src/hardware/block_device/left_empty.rs");
    assert!(left.contains(".filter(|(_, g)| same_program(g.name, program))"));
    assert!(left
        .contains(".any(|(i, g)| ended(i, g.state.pid()).is_some_and(|e| e.end == End::Empty))"));
    // The end the census reads is the end the walk reads (boot_class End::Empty).
    let class = read("src/hardware/block_device/boot_class.rs");
    assert!(class.contains("    /// A controller with no disk it can serve.\n    Empty,"));
}
