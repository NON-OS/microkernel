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

//! Two clients on one bus, a touchpad driver and a keyboard driver, each in
//! a seat of its own through the shipping handlers: each is named a
//! different device first, holds the one it read the HID descriptor of, and
//! never reaches the other's; a third client has no seat and reaches
//! nothing; a device one client refuses goes to neither.

use nonos_i2cmodel::{Bus, Config, Designware};
use nonos_libc::{own, take_reply};

use super::acpi::named_once_by;
use super::client::transfer_errno_from as xfer;
use super::declared::{here, pad_at, reached};
use crate::bench::{settled, GEMINI_LAKE_HZ};
use crate::driver::Driver;
use crate::protocol::{parse, Request, E_INVAL, E_OK, IPC_PAYLOAD_MAX, OP_REFUSE_HID};
use crate::regs::{self, Attached};
use crate::server::handlers::refuse_hid;
use crate::transaction::Presence;

const PAD: u8 = 0x15;
const KEYS: u8 = 0x2C;
const ABSENT: u8 = 0x10;
const TOUCH: u32 = 42;
const TYPE: u32 = 43;
const THIRD: u32 = 44;
/// The HID descriptor register, as both declarations name it.
const DESC: [u8; 2] = [0x01, 0x00];

/// A touchpad and a keyboard declared and fitted on one controller, bound
/// while both slept, so both are in the open reach.
fn shared_bus() -> (Driver, Attached) {
    let bus = Bus::default().with(pad_at(PAD)).with(pad_at(KEYS));
    let a = regs::attach(Designware::new(Config::LPSS, bus));
    let declared = [here(PAD), here(KEYS)];
    (settled(GEMINI_LAKE_HZ, &declared[0], Presence::Absent, &declared).expect("bind"), a)
}

/// The same bus bound once the touchpad returned its descriptor to setup's
/// probe, with a third declaration, a pad this chassis does not carry.
fn probed_bus() -> (Driver, Attached) {
    let bus = Bus::default().with(pad_at(PAD)).with(pad_at(KEYS));
    let a = regs::attach(Designware::new(Config::LPSS, bus));
    let declared = [here(PAD), here(KEYS), here(ABSENT)];
    let found = Presence::HidDescriptor(0x0001);
    (settled(GEMINI_LAKE_HZ, &declared[0], found, &declared).expect("bind"), a)
}

fn refuse(d: &Driver, pid: u32, addr: u8) -> i32 {
    let mut out = [0u8; IPC_PAYLOAD_MAX];
    refuse_hid::handle(d, pid, &Request { op: OP_REFUSE_HID, request_id: 5 }, &[addr], &mut out);
    let (_, bytes) = take_reply().expect("the handler replied");
    let (_, payload) = parse(&bytes).expect("the reply parses");
    i32::from_le_bytes(payload[0..4].try_into().expect("a status"))
}

#[test]
fn each_client_holds_the_device_it_read_and_never_reaches_the_other() {
    let (d, _a) = shared_bus();
    assert_eq!(xfer(&d, TOUCH, PAD, &DESC, 30), E_OK);
    assert_eq!(xfer(&d, TYPE, PAD, &DESC, 30), E_INVAL, "the keyboard driver reached the pad");
    assert_eq!(xfer(&d, TYPE, KEYS, &DESC, 30), E_OK);
    assert_eq!(xfer(&d, TOUCH, KEYS, &DESC, 30), E_INVAL, "the pad driver reached the keys");
    assert_eq!(reached(&d.reach_for(TOUCH)), [PAD]);
    assert_eq!(reached(&d.reach_for(TYPE)), [KEYS]);
    assert_eq!(xfer(&d, TOUCH, PAD, &[0x03, 0x00], 2), E_OK, "the pad still answers its driver");
}

#[test]
fn two_clients_are_named_different_devices_and_a_held_one_is_named_to_no_other() {
    let (d, _a) = shared_bus();
    let first = |pid| named_once_by(&d, pid).map(|n| n.0);
    assert_eq!((first(TOUCH), first(TYPE)), (Some(PAD), Some(KEYS)));
    assert_eq!(xfer(&d, TOUCH, PAD, &DESC, 30), E_OK);
    for _ in 0..4 {
        assert_eq!(first(TYPE), Some(KEYS), "a held device was named to another client");
        assert_eq!(first(TOUCH), Some(PAD), "the holder was named another device");
    }
}

#[test]
fn a_client_past_the_seats_of_a_bus_reaches_nothing() {
    let (d, _a) = shared_bus();
    assert!(reached(&d.reach_for(0)).is_empty(), "the kernel's pid 0 was seated");
    let _ = (d.reach_for(TOUCH), d.reach_for(TYPE));
    assert!(reached(&d.reach_for(THIRD)).is_empty(), "a third client was given a reach");
    assert_eq!(xfer(&d, THIRD, PAD, &DESC, 30), E_INVAL);
    assert_eq!(named_once_by(&d, THIRD), None);
}

#[test]
fn a_device_one_client_refuses_goes_to_neither_and_the_other_keeps_its_own() {
    let (d, _a) = shared_bus();
    assert_eq!(xfer(&d, TYPE, KEYS, &DESC, 30), E_OK);
    assert_eq!(xfer(&d, TOUCH, PAD, &DESC, 30), E_OK);
    assert_eq!(refuse(&d, TOUCH, KEYS), E_INVAL, "a client refused a device another holds");
    assert_eq!(reached(&d.reach_for(TYPE)), [KEYS], "the keys left their driver's reach");
    assert_eq!(refuse(&d, TOUCH, PAD), E_OK);
    assert!(reached(&d.reach_for(TOUCH)).is_empty(), "the refusing client reached something");
    assert_eq!(reached(&d.reach_for(TYPE)), [KEYS]);
    assert_eq!(refuse(&d, TYPE, KEYS), E_OK);
    assert!(reached(&d.reach_for(TYPE)).is_empty() && reached(&d.reach_for(TOUCH)).is_empty());
}

#[test]
fn a_bind_by_probe_keeps_each_device_that_answers_and_nothing_that_does_not() {
    let (d, _a) = probed_bus();
    assert_eq!(reached(&d.reach.get()), [PAD, KEYS], "the open reach after a bind by probe");
    assert_eq!(named_once_by(&d, TOUCH).map(|n| n.0), Some(PAD), "the bound pad comes first");
    assert_eq!(named_once_by(&d, TYPE).map(|n| n.0), Some(KEYS));
    assert_eq!(xfer(&d, TYPE, KEYS, &DESC, 30), E_OK);
    assert_eq!(xfer(&d, TOUCH, PAD, &DESC, 30), E_OK);
    assert_eq!(xfer(&d, TOUCH, ABSENT, &DESC, 30), E_INVAL, "a pad nothing answers for");
    assert_eq!(
        (reached(&d.reach_for(TOUCH)), reached(&d.reach_for(TYPE))),
        (vec![PAD], vec![KEYS])
    );
}

/// The registry names the touchpad driver and the keyboard driver as the
/// owners of the two HID endpoints.
fn owners(touch: u32, typing: u32) -> [nonos_libc::Owned; 2] {
    [own(b"driver.i2c_hid0", touch), own(b"driver.i2c_hid1", typing)]
}

#[test]
fn a_client_started_again_gets_its_device_back() {
    let (d, _a) = shared_bus();
    let _o = owners(TOUCH, TYPE);
    assert_eq!(xfer(&d, TOUCH, PAD, &DESC, 30), E_OK);
    assert_eq!(xfer(&d, TYPE, KEYS, &DESC, 30), E_OK);
    const AGAIN: u32 = 52;
    let _again = own(b"driver.i2c_hid0", AGAIN);
    assert_eq!(xfer(&d, AGAIN, PAD, &DESC, 30), E_OK, "the restarted driver lost its pad");
    assert_eq!(reached(&d.reach_for(AGAIN)), [PAD]);
    assert_eq!(reached(&d.reach_for(TYPE)), [KEYS], "the live keyboard driver lost its seat");
    assert!(reached(&d.reach_for(TOUCH)).is_empty(), "the gone pid still reaches the pad");
}

#[test]
fn a_stranger_never_frees_a_live_seat() {
    let (d, _a) = shared_bus();
    let _o = owners(TOUCH, TYPE);
    assert_eq!(xfer(&d, TOUCH, PAD, &DESC, 30), E_OK);
    assert_eq!(xfer(&d, TYPE, KEYS, &DESC, 30), E_OK);
    assert_eq!(xfer(&d, THIRD, PAD, &DESC, 30), E_INVAL);
    assert_eq!(xfer(&d, THIRD, KEYS, &DESC, 30), E_INVAL);
    assert_eq!(reached(&d.reach_for(TOUCH)), [PAD]);
    assert_eq!(reached(&d.reach_for(TYPE)), [KEYS]);
}
