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

//! A driver serving two controllers, a touchpad on one and a keyboard on
//! the other, each modelled at its own window: the touchpad driver and the
//! keyboard driver each go to the bus of their own device and sit there, a
//! client that gives back everything on one bus goes to the other, a client
//! with nothing left anywhere reaches nothing, and the controllers set up
//! beyond the first are the ones a declared device names.

use nonos_i2cmodel::{Bus, Config, Designware};

use super::acpi::named_once_by;
use super::client::transfer_errno_from as xfer;
use super::declared::{on, pad_at, reached};
use crate::bench::{controller, settled_at, GEMINI_LAKE_HZ};
use crate::discover::{AcpiTouchpad, Found};
use crate::driver::Driver;
use crate::protocol::{E_INVAL, E_OK};
use crate::regs::{self, Attached};
use crate::server::route::bus_for;
use crate::setup::order::also_named;
use crate::transaction::Presence;

const PAD: u8 = 0x15;
const KEYS: u8 = 0x2C;
const TOUCH: u32 = 42;
const TYPE: u32 = 43;
const THIRD: u32 = 44;
const DESC: [u8; 2] = [0x01, 0x00];
/// The second controller's register window on the bench.
const SECOND: u64 = 0x1000;

fn controllers() -> [Found; 2] {
    [controller(), Found { device_id: 2, pci_device: 0x31AE, ..controller() }]
}

/// The touchpad on the first controller, a keyboard on the second, each
/// bound by setup's probe.
fn two_buses() -> (Vec<Driver>, [Attached; 2]) {
    let [a, b] = controllers();
    let attached = [
        regs::attach(Designware::new(Config::LPSS, Bus::default().with(pad_at(PAD)))),
        regs::attach_at(SECOND, Designware::new(Config::LPSS, Bus::default().with(pad_at(KEYS)))),
    ];
    let targets = [on(a.device_id, PAD), on(b.device_id, KEYS)];
    let found = Presence::HidDescriptor(0x0001);
    let first = settled_at(0, &a, GEMINI_LAKE_HZ, &targets[0], found, &targets).expect("bind");
    let second =
        settled_at(SECOND, &b, GEMINI_LAKE_HZ, &targets[1], found, &targets).expect("bind");
    (vec![first, second], attached)
}

fn bus_of(buses: &[Driver], pid: u32) -> u64 {
    bus_for(buses, pid).expect("a bus").device_id
}

#[test]
fn each_driver_goes_to_the_bus_of_its_own_device_and_stays_there() {
    let (buses, _a) = two_buses();
    assert_eq!((bus_of(&buses, TOUCH), bus_of(&buses, TYPE)), (1, 2));
    let touch = bus_for(&buses, TOUCH).expect("a bus");
    assert_eq!(named_once_by(touch, TOUCH).map(|n| n.0), Some(PAD));
    assert_eq!(xfer(touch, TOUCH, PAD, &DESC, 30), E_OK);
    let keys = bus_for(&buses, TYPE).expect("a bus");
    assert_eq!(named_once_by(keys, TYPE).map(|n| n.0), Some(KEYS));
    assert_eq!(xfer(keys, TYPE, KEYS, &DESC, 30), E_OK, "the keyboard did not answer on its bus");
    assert_eq!(xfer(keys, TYPE, PAD, &DESC, 30), E_INVAL, "the pad's address on the keys' bus");
    for _ in 0..3 {
        assert_eq!((bus_of(&buses, TOUCH), bus_of(&buses, TYPE)), (1, 2), "a driver moved bus");
    }
    assert_eq!(reached(&buses[0].reach_for(TOUCH)), [PAD]);
    assert_eq!(reached(&buses[1].reach_for(TYPE)), [KEYS]);
}

#[test]
fn a_client_with_nothing_left_on_its_bus_goes_to_the_other() {
    let (buses, _a) = two_buses();
    assert_eq!(bus_of(&buses, TOUCH), 1);
    let first = &buses[0];
    let _ = first.reach_for(TOUCH);
    let refused = first.refused.get().with(PAD, 0x0001);
    first.refused.set(refused);
    first.reach.set(first.fallback.without(&refused));
    assert!(reached(&first.reach_for(TOUCH)).is_empty());
    assert_eq!(bus_of(&buses, TOUCH), 2, "it stayed on a bus with nothing left for it");
}

#[test]
fn a_client_with_nothing_left_anywhere_reaches_nothing() {
    let (buses, _a) = two_buses();
    for (pid, bus, addr) in [(TOUCH, 0, PAD), (TYPE, 1, KEYS)] {
        assert_eq!(xfer(bus_for(&buses, pid).expect("a bus"), pid, addr, &DESC, 30), E_OK);
        assert_eq!(bus_for(&buses, pid).expect("a bus").device_id, buses[bus].device_id);
    }
    let third = bus_for(&buses, THIRD).expect("a bus");
    assert!(reached(&third.reach_for(THIRD)).is_empty(), "a third client reached a device");
    assert!(bus_for(&[], TOUCH).is_none(), "a bus with no controller");
}

#[test]
fn the_controllers_served_beyond_the_first_are_those_a_declared_device_names() {
    let mut cands = controllers().to_vec();
    cands.push(Found { device_id: 3, pci_device: 0x31B0, ..controller() });
    cands.push(Found { device_id: 4, pci_device: 0x31B2, ..controller() });
    let unaddressed = AcpiTouchpad { addr: 0, ..on(4, 0) };
    let targets = [on(1, PAD), on(3, KEYS), unaddressed];
    assert_eq!(also_named(&cands, &targets, 1).collect::<Vec<_>>(), [2], "only the third");
    assert_eq!(also_named(&cands, &targets, 3).collect::<Vec<_>>(), [0], "only the first");
    assert!(also_named(&cands, &[], 1).next().is_none());
}

#[test]
fn a_client_started_again_goes_back_to_the_bus_of_its_device() {
    let (buses, _a) = two_buses();
    let _o =
        [nonos_libc::own(b"driver.i2c_hid0", TOUCH), nonos_libc::own(b"driver.i2c_hid1", TYPE)];
    for (pid, addr) in [(TOUCH, PAD), (TYPE, KEYS)] {
        assert_eq!(xfer(bus_for(&buses, pid).expect("a bus"), pid, addr, &DESC, 30), E_OK);
    }
    const AGAIN: u32 = 53;
    let _again = nonos_libc::own(b"driver.i2c_hid1", AGAIN);
    assert_eq!(bus_of(&buses, AGAIN), 2, "the restarted keyboard driver went to another bus");
    let keys = bus_for(&buses, AGAIN).expect("a bus");
    assert_eq!(xfer(keys, AGAIN, KEYS, &DESC, 30), E_OK, "the keyboard was not given back");
    assert_eq!(bus_of(&buses, TOUCH), 1);
}
