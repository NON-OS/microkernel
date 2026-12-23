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

//! net.udp against bytes worked out apart from its own checksum code, so a
//! sum that leaves out the pseudo-header or an odd last byte is caught
//! though build and parse would still agree; and the size bounds of build.

use crate::udp::{build, parse, BuildRequest, HDR_LEN};

const SRC: [u8; 4] = [192, 168, 0, 1];
const DST: [u8; 4] = [192, 168, 0, 2];
/// 1234 to 5678, "abc": the RFC 768 sum over the pseudo-header worked by
/// hand, the odd last byte padded with a zero after it.
const WIRE: [u8; 11] = [0x04, 0xd2, 0x16, 0x2e, 0x00, 0x0b, 0x9f, 0x21, b'a', b'b', b'c'];

#[test]
fn a_datagram_is_built_to_the_bytes_worked_out_by_hand() {
    let req = BuildRequest { src: SRC, dst: DST, src_port: 1234, dst_port: 5678, payload: b"abc" };
    let mut out = [0u8; 11];
    assert_eq!(build(&req, &mut out).ok(), Some(11));
    assert_eq!(out, WIRE);
    assert!(parse(&SRC, &DST, &WIRE).is_ok());
    let other = [192, 168, 0, 3];
    assert!(parse(&other, &DST, &WIRE).is_err(), "the source is in the sum");
}

#[test]
fn a_datagram_past_sixty_four_kib_or_its_buffer_is_refused() {
    let big = vec![0u8; u16::MAX as usize - HDR_LEN + 1];
    let req = BuildRequest { src: SRC, dst: DST, src_port: 1, dst_port: 2, payload: &big };
    let mut out = vec![0u8; big.len() + HDR_LEN];
    assert!(build(&req, &mut out).is_err(), "its length does not fit the header");
    let req = BuildRequest { payload: b"abc", ..req };
    assert!(build(&req, &mut [0u8; 10]).is_err(), "one byte short");
}
