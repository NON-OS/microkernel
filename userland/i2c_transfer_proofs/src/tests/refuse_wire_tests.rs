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

//! OP_REFUSE_HID through the shipping handler: the device the HID driver
//! gives back leaves the reach, the other pads declared on the controller
//! are named after it, and an address not in reach, or a body of any other
//! length, is refused with nothing changed.

use nonos_libc::take_reply;

use super::kept::reply_buffer;
use super::multi_sku::{bound, named, FITTED, FITTED_REG, PADS};
use crate::driver::Driver;
use crate::protocol::{parse, Request, E_INVAL, E_OK, OP_REFUSE_HID};
use crate::server::handlers::refuse_hid;
use crate::transaction::Presence;

fn refuse(d: &Driver, body: &[u8]) -> i32 {
    let mut out = reply_buffer();
    refuse_hid::handle(d, 42, &Request { op: OP_REFUSE_HID, request_id: 3 }, body, &mut out);
    let (_, bytes) = take_reply().expect("the handler replied");
    let (_, payload) = parse(&bytes).expect("the reply parses");
    i32::from_le_bytes(payload[..4].try_into().expect("a status"))
}

fn reached(d: &Driver) -> Vec<u8> {
    (0..=u8::MAX).filter(|&a| d.reach.get().allows(a)).collect()
}

#[test]
fn the_device_given_back_leaves_and_the_others_declared_are_named() {
    let (d, _a) = bound(Presence::HidDescriptor(FITTED_REG));
    assert_eq!(reached(&d), [FITTED], "a pad that answered the probe is alone in reach");
    assert_eq!(refuse(&d, &[FITTED]), E_OK);
    let mut left = vec![PADS[0], PADS[2]];
    left.sort_unstable();
    assert_eq!(reached(&d), left);
    let names = named(&d, 4);
    assert!(names.iter().all(|a| *a != FITTED) && names.len() == 4, "{names:?}");
    assert!(names.contains(&PADS[0]) && names.contains(&PADS[2]), "{names:?}");
}

#[test]
fn an_address_not_in_reach_or_a_bad_body_changes_nothing() {
    let (d, _a) = bound(Presence::HidDescriptor(FITTED_REG));
    for body in [&[PADS[0]][..], &[0x50], &[0x00], &[], &[FITTED, 0]] {
        assert_eq!(refuse(&d, body), E_INVAL, "{body:?}");
        assert_eq!(reached(&d), [FITTED], "{body:?} changed the reach");
    }
}

#[test]
fn every_pad_given_back_leaves_nothing_in_reach_and_none_returns() {
    let (d, _a) = bound(Presence::Absent);
    for _ in 0..PADS.len() {
        let next = named(&d, 1)[0];
        assert_eq!(refuse(&d, &[next]), E_OK);
        assert!(!d.reach.get().allows(next), "{next:#04x} stayed in reach");
    }
    assert!(reached(&d).is_empty());
    assert!(named(&d, 3).is_empty(), "a pad given back was named again");
}
