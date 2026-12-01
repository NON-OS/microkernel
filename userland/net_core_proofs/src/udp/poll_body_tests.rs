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

use super::poll_body::poll_port;
use crate::protocol::udp::E_BAD_LEN;

#[test]
fn an_empty_or_one_byte_body_is_bad_length() {
    assert_eq!(poll_port(&[]), Err(E_BAD_LEN));
    assert_eq!(poll_port(&[0x35]), Err(E_BAD_LEN));
}

#[test]
fn two_bytes_are_the_port_little_endian() {
    assert_eq!(poll_port(&[0x35, 0x00]), Ok(53));
    assert_eq!(poll_port(&[0xE9, 0x14]), Ok(5353));
}

#[test]
fn the_ends_of_the_port_range_decode() {
    assert_eq!(poll_port(&[0x00, 0x00]), Ok(0));
    assert_eq!(poll_port(&[0xFF, 0xFF]), Ok(u16::MAX));
}

#[test]
fn bytes_after_the_port_are_ignored() {
    assert_eq!(poll_port(&[0x35, 0x00, 0xAA, 0xBB, 0xCC]), Ok(53));
}
