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
//! Naming the machine's audio when it cannot play.
//! A Deauthentication or Disassociation frame read, and the frames the
//! station sends to leave and to authenticate, laid out byte by byte. A
//! reason is taken only from the access point, sent to this station or to
//! everyone, in a management frame of one of the two leaving subtypes.

use nonos_wifi_core::dot11::auth::{auth_frame, deauth_frame, parse_leave};

const US: [u8; 6] = [0x02, 0, 0, 0, 0, 0x01];
const AP: [u8; 6] = [0x02, 0, 0, 0, 0, 0x0a];
const OTHER: [u8; 6] = [0x02, 0, 0, 0, 0, 0x77];

/// A management frame of `subtype` from `from` to `to`, reason 0x0102.
fn leave(subtype: u8, to: [u8; 6], from: [u8; 6]) -> Vec<u8> {
    let mut f = vec![subtype << 4, 0, 0, 0];
    f.extend_from_slice(&to);
    f.extend_from_slice(&from);
    f.extend_from_slice(&from);
    f.extend_from_slice(&[0, 0, 0x02, 0x01]);
    f
}

#[test]
fn a_reason_is_taken_from_the_ap_to_us_or_everyone_in_either_subtype() {
    assert_eq!(parse_leave(&leave(12, US, AP), &US, &AP), Some(0x0102), "deauthentication");
    assert_eq!(parse_leave(&leave(10, US, AP), &US, &AP), Some(0x0102), "disassociation");
    assert_eq!(parse_leave(&leave(12, [0xff; 6], AP), &US, &AP), Some(0x0102), "to everyone");
}

#[test]
fn any_other_frame_gives_no_reason() {
    assert_eq!(parse_leave(&leave(12, OTHER, AP), &US, &AP), None, "for another station");
    assert_eq!(parse_leave(&leave(12, US, OTHER), &US, &AP), None, "from another transmitter");
    assert_eq!(parse_leave(&leave(11, US, AP), &US, &AP), None, "authentication");
    let mut data = leave(12, US, AP);
    data[0] |= 0x08;
    assert_eq!(parse_leave(&data, &US, &AP), None, "a data frame of that subtype");
    let f = leave(12, US, AP);
    assert_eq!(parse_leave(&f[..25], &US, &AP), None, "half a reason");
}

#[test]
fn the_frames_the_station_sends_are_laid_out_as_the_standard_says() {
    let d = deauth_frame(US, AP, 0, 0x0102);
    assert_eq!(d[0], 12 << 4, "a Deauthentication");
    assert_eq!((&d[4..10], &d[10..16], &d[16..22]), (&AP[..], &US[..], &AP[..]));
    assert_eq!(&d[24..], [0x02, 0x01], "the reason, least significant octet first");
    let a = auth_frame(US, AP, 0, 3, 2, 0x0105, &[9, 9]);
    assert_eq!(a[0], 11 << 4, "an Authentication");
    assert_eq!(&a[24..], [3, 0, 2, 0, 0x05, 0x01, 9, 9], "algorithm, sequence, status, body");
}
