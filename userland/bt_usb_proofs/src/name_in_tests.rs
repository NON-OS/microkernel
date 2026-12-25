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
//! The name an advertisement gives, as the driver keeps it for the bond:
//! the complete local name, else the shortened one, else none; the octets
//! as sent, a structure that runs past the end ending the walk.

use crate::link::pick::name_in;
use nonos_bt_wire::addr::{AddrType, BdAddr};
use nonos_bt_wire::hci::reports::AdvReport;

fn report(data: &[u8]) -> AdvReport<'_> {
    let addr = BdAddr([1, 2, 3, 4, 5, 0xc6]);
    AdvReport { event_type: 0x00, addr_type: AddrType::Random, addr, data, rssi: -40 }
}

const FLAGS: [u8; 3] = [2, 0x01, 0x06];
const HID: [u8; 4] = [3, 0x03, 0x12, 0x18];

#[test]
fn the_complete_name_is_taken_before_the_shortened_one() {
    let both =
        [&FLAGS[..], &[4, 0x08, b'K', b'e', b'y'], &HID, &[6, 0x09, b'K', b'e', b'y', b's', b'1']]
            .concat();
    assert_eq!(name_in(&report(&both)), b"Keys1");
    let short = [&FLAGS[..], &[4, 0x08, b'K', b'e', b'y'], &HID].concat();
    assert_eq!(name_in(&report(&short)), b"Key");
    assert_eq!(name_in(&report(&[&FLAGS[..], &HID].concat())), b"", "no name given");
}

#[test]
fn the_octets_are_taken_as_sent_and_a_broken_walk_gives_none() {
    let odd = [&[5u8, 0x09, 0xff, 0x1b, b'[', 0x00][..], &HID].concat();
    assert_eq!(name_in(&report(&odd)), [0xff, 0x1b, b'[', 0x00], "Settings makes them safe");
    let past = [&FLAGS[..], &[9, 0x09, b'K']].concat();
    assert_eq!(name_in(&report(&past)), b"", "a name that runs past the end");
    assert_eq!(name_in(&report(&[0, 0x09, b'K'])), b"", "a zero length ends the data");
}
