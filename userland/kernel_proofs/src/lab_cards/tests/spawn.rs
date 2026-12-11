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

use super::read;

#[test]
fn a_lab_build_spawns_the_lab_driver_and_pins_it_and_no_other_build_does() {
    let plan = read("src/userspace/init/spawn_plan/drivers_virtio_display/net.rs");
    let gate = "#[cfg(all(feature = \"nonos-capsule-driver-virtio-net\", feature = \"nonos-lab-raw-net\"))]\nfn spawn_lab_net() {";
    assert!(plan.contains(gate));
    let net = read("src/hardware/virtio_net_capsule/mod.rs");
    assert!(net.contains("#[cfg(feature = \"nonos-lab-raw-net\")]\nmod lab;"));
    let table = read("src/hardware/broker/scope_table.rs");
    assert!(table.contains("#[cfg(feature = \"nonos-lab-raw-net\")]\n    (\"driver.virtio_net1\","));
    let table = read("src/hardware/broker/scope_lab_pins.rs");
    assert!(table.contains(
        "#[cfg(not(feature = \"nonos-lab-raw-net\"))]\npub(super) const PINS: &[Pin] = &[];"
    ));
    assert!(table
        .contains("(\"driver.virtio_net0\", crate::hardware::broker::lab_nic::LAB_NIC, false),"));
    assert!(table
        .contains("(\"driver.virtio_net1\", crate::hardware::broker::lab_nic::LAB_NIC, true),"));
    // The two virtio-net drivers are the only rows held to the lab location.
    assert_eq!(table.matches("crate::hardware::broker::lab_nic::LAB_NIC").count(), 2);
    let scope = read("src/hardware/broker/scope.rs");
    assert!(
        scope.contains("&& pinned(table::PINS, service, d.at)"),
        "the pins are applied to every claim"
    );
    // The build script, named from here so the flake carries it with this crate.
    let build = include_str!("../../../../../build_lab_nic.rs");
    assert!(build.contains("(true, None) => panic!("), "a lab build without a location fails");
    // However rustfmt wraps the arm, it panics, naming the setting.
    let arm = build.find("(false, Some(_)) =>").expect("a location without a lab build");
    let said = "panic!(\"NONOS_LAB_NIC_BDF is set for a kernel without nonos-lab-raw-net\")";
    assert!(
        build[arm..]
            .trim_start_matches("(false, Some(_)) =>")
            .trim_start()
            .trim_start_matches('{')
            .trim_start()
            .starts_with(said),
        "a location without a lab build fails"
    );
}
