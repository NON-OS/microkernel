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

//! The MAC header a protected frame is read past (IEEE Std 802.11-2020,
//! 9.3.2.1): Address 4 when both DS bits are set, QoS Control in a QoS
//! data frame, HT Control after it when Order is set; a frame shorter
//! than its own header is none. A frame with every field round trips.

use nonos_wifi_core::dot11::ccmp::{decrypt, encrypt, view};

const TK: [u8; 16] = [0x3c; 16];

/// A frame of `len` octets under frame control `fc`; any QoS Control
/// read from it gives TID 7.
fn frame(fc: u16, len: usize) -> Vec<u8> {
    let mut f = vec![0x77; len];
    f[..2].copy_from_slice(&fc.to_le_bytes());
    f
}

#[test]
fn each_optional_field_lengthens_the_header() {
    let cases = [
        (0x0008, 24, None),
        (0x0308, 30, None),
        (0x0088, 26, Some(24)),
        (0x8088, 30, Some(24)),
        (0x8388, 36, Some(30)),
        (0x8008, 24, None),
    ];
    for (fc, hdr, qos) in cases {
        let v = view(&frame(fc, hdr)).expect("a whole header");
        assert_eq!((v.fc, v.hdr_len, v.qos_at), (fc, hdr, qos), "{fc:#06x}");
        assert_eq!(v.tid, if qos.is_some() { 7 } else { 0 });
        assert!(view(&frame(fc, hdr - 1)).is_none(), "{fc:#06x} cut short");
    }
}

#[test]
fn a_frame_with_every_field_round_trips() {
    let mut f = frame(0x8388, 36);
    f.extend((0..40).map(|i| i as u8));
    let p = encrypt(&f, 9, &TK).unwrap();
    assert_eq!(&p[..36], &[&[0x88, 0xc3][..], &f[2..36]].concat()[..]);
    assert_eq!(decrypt(&p, &TK).as_deref(), Some(&f[36..]));
}
