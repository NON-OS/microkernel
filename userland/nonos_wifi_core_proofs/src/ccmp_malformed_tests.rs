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

//! CCMP framing refuses a frame whose key-id octet lacks ExtIV, whose PN
//! needs all six octets, and a frame with no room left for its MIC.

use super::gcmp_frame_tests::data;
use nonos_wifi_core::dot11::ccmp::{decrypt, encrypt, pn_and_key};

const TK: [u8; 16] = [0x3c; 16];

#[test]
fn a_header_without_ext_iv_is_refused() {
    let p = encrypt(&data(false), 7, &TK).unwrap();
    assert_eq!(pn_and_key(&p, 24), Some((7, 0)));
    assert!(decrypt(&p, &TK).is_some());
    let mut q = p.clone();
    q[24 + 3] &= !0x20;
    assert_eq!(pn_and_key(&q, 24), None);
    assert_eq!(decrypt(&q, &TK), None);
}

#[test]
fn a_frame_without_room_for_its_mic_has_no_header() {
    let p = encrypt(&data(false), 7, &TK).unwrap();
    let whole = 24 + 8 + 8;
    assert_eq!(pn_and_key(&p[..whole], 24), Some((7, 0)));
    for cut in 24 + 8..whole {
        assert_eq!(pn_and_key(&p[..cut], 24), None, "{cut} octets");
        assert_eq!(decrypt(&p[..cut], &TK), None);
    }
}
