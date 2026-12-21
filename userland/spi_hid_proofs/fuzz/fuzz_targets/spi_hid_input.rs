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

//! Any bytes as what a touchpad over SPI answers: an input report header,
//! the body after it, and a device descriptor. A header is taken only with
//! the version and sync byte it must carry, and names a body of whole
//! words no transfer outgrows; a body is taken only with all the content
//! its own length names, and that content is a slice of the bytes read; a
//! descriptor is taken only when it gives its own length as the one known.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_spi_hid::{body, descriptor, header, BODY_HEAD, BODY_MAX, DEVICE_DESCRIPTOR_LEN};
use nonos_spi_hid::{HEADER_LEN, HEADER_SYNC, HEADER_VERSION};

fn check_header(h: [u8; HEADER_LEN]) {
    if let Some(got) = header(h) {
        assert!(u32::from(h[0] & 0xF) == HEADER_VERSION && h[3] == HEADER_SYNC);
        assert!(got.body_len % 4 == 0 && got.body_len <= BODY_MAX);
    }
}

fn check_body(b: &[u8]) {
    if let Some(got) = body(b) {
        let len = usize::from(u16::from_le_bytes([b[1], b[2]]));
        assert_eq!(got.content.len(), len);
        assert!(BODY_HEAD + len <= b.len());
        assert_eq!(got.content, &b[BODY_HEAD..BODY_HEAD + len]);
        assert_eq!((got.kind, got.id), (b[0], b[3]));
    }
}

fn check_descriptor(d: &[u8]) {
    if let Some(got) = descriptor(d) {
        assert!(d.len() >= DEVICE_DESCRIPTOR_LEN);
        assert_eq!(usize::from(u16::from_le_bytes([d[0], d[1]])), DEVICE_DESCRIPTOR_LEN);
        assert_eq!(got.product, u16::from_le_bytes([d[14], d[15]]));
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((h, rest)) = data.split_first_chunk::<HEADER_LEN>() else { return };
    check_header(*h);
    let cut = header(*h).map_or(rest.len(), |g| g.body_len.min(rest.len()));
    let (b, d) = rest.split_at(cut);
    check_body(b);
    check_descriptor(d);
    check_descriptor(rest);
});
