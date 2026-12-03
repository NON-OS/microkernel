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

//! A lab build's location pins, in the kernel's own scope code: one location
//! split between the two virtio-net drivers, and a build with none holding
//! nobody. kernel_proofs::lab_cards proves the rule for every location.

use super::scope::{admits, pinned, Seen};

const LAB: Bdf = (0, 0, 4, 0);
/// segment, bus, device, function.
type Bdf = (u16, u8, u8, u8);
/// A service, the lab location, and whether it may claim only that one.
type Pin = (&'static str, Bdf, bool);

const PINS: [Pin; 2] = [("driver.virtio_net0", LAB, false), ("driver.virtio_net1", LAB, true)];

#[test]
fn the_pins_split_one_location_between_the_two_drivers() {
    let lab = |l| pinned(&PINS, "driver.virtio_net1", l);
    let up = |l| pinned(&PINS, "driver.virtio_net0", l);
    assert!(lab(Some(LAB)) && !up(Some(LAB)), "the lab card is the lab driver's");
    assert!(
        !lab(Some((0, 0, 3, 0))) && up(Some((0, 0, 3, 0))),
        "the uplink is the uplink driver's"
    );
    assert!(!lab(Some((0, 0, 4, 1))), "the next function over is not the lab card");
    assert!(!lab(None) && !up(None), "an unknown location is neither's");
    assert!(pinned(&PINS, "driver.e1000_0", None), "an unpinned driver is not held to a place");
}

/* This build has no lab feature: nothing is pinned, the uplink driver takes
 * virtio-net wherever it is, and there is no lab driver to claim anything. */
#[test]
fn a_build_without_the_lab_pins_nothing_and_has_no_lab_driver() {
    let virtio = |at| Seen {
        bus: 1,
        vendor: 0x1AF4,
        device: 0x1000,
        class: 0,
        pci_class: 2,
        pci_sub: 0,
        progif: 0,
        at,
    };
    for at in [None, Some(LAB), Some((0, 0, 3, 0))] {
        assert!(admits("driver.virtio_net0", &virtio(at)), "{at:?}");
        assert!(!admits("driver.virtio_net1", &virtio(at)), "{at:?}");
    }
}
