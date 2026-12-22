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

//! The request header refuses what is not a request of this protocol:
//! one octet off the magic or the version, or one octet short of the
//! header, and the header is not read; whole, it is read whatever its
//! payload length.

use crate::protocol::{decode_request, encode_response_header, Request, HDR_LEN};

/// A whole header as the driver writes one: its magic and version, op 3
/// and the largest payload length.
fn header() -> [u8; HDR_LEN] {
    let mut h = [0u8; HDR_LEN];
    let req = Request { op: 3, flags: 0, request_id: 9, payload_len: 0 };
    encode_response_header(&mut h, &req, u32::MAX);
    h
}

#[test]
fn another_magic_or_version_is_refused() {
    assert_eq!(decode_request(&header()).map(|r| (r.op, r.payload_len)), Some((3, u32::MAX)));
    for at in 0..6 {
        for bit in 0..8 {
            let mut h = header();
            h[at] ^= 1 << bit;
            assert!(decode_request(&h).is_none(), "octet {at} bit {bit}");
        }
    }
}

#[test]
fn a_short_header_is_refused() {
    let h = header();
    for n in 0..HDR_LEN {
        assert!(decode_request(&h[..n]).is_none(), "{n} octets");
    }
}
