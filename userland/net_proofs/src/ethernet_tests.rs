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

//! The 14-byte Ethernet header of net.l2: destination, then source, then a
//! big-endian ethertype, read and written at exactly that length and
//! refused one byte short.

use super::frame::payload_of;
use super::{EthHeader, ETHERTYPE_ARP, HDR_LEN};

const FRAME: [u8; 15] = [1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 0x08, 0x06, 0xAA];

#[test]
fn the_header_is_destination_source_and_ethertype() {
    let h = EthHeader::parse(&FRAME[..HDR_LEN]).expect("exactly a header");
    assert_eq!((h.dst, h.src, h.ethertype), ([1; 6], [2; 6], ETHERTYPE_ARP));
    let mut out = [0u8; HDR_LEN];
    assert!(h.write(&mut out));
    assert_eq!(out, FRAME[..HDR_LEN]);
    assert_eq!(payload_of(&FRAME), Some(&[0xAA][..]));
    assert_eq!(payload_of(&FRAME[..HDR_LEN]), Some(&[][..]));
}

#[test]
fn one_byte_short_of_a_header_is_refused() {
    let short = &FRAME[..HDR_LEN - 1];
    assert!(EthHeader::parse(short).is_none());
    assert!(payload_of(short).is_none());
    let h = EthHeader { dst: [1; 6], src: [2; 6], ethertype: ETHERTYPE_ARP };
    assert!(!h.write(&mut [0u8; HDR_LEN - 1]));
}
