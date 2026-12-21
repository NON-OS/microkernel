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

//! The relay message header net.anon lays into a cell, against tor-spec
//! section 6.1: command, recognized, StreamID, Digest, Length, then Data.

use crate::cell::geometry::{PAYLOAD_BYTES, RELAY_BODY_BYTES};
use crate::cell::relay::{body, pack, unpack, RelayHeader};

const BEGIN: u8 = 1;

fn header(stream: u16) -> RelayHeader {
    RelayHeader { command: BEGIN, recognized: 0, stream, length: 0 }
}

#[test]
fn the_header_is_eleven_bytes_and_leaves_498_for_data() {
    assert_eq!(PAYLOAD_BYTES, 509);
    assert_eq!(RELAY_BODY_BYTES, 498);
}

#[test]
fn pack_lays_each_field_at_its_offset_big_endian() {
    let p =
        pack(&RelayHeader { command: 2, recognized: 0x0102, stream: 0x1234, length: 0 }, b"abc")
            .expect("three bytes fit");
    assert_eq!(p[0], 2, "command");
    assert_eq!(&p[1..3], &[0x01, 0x02], "recognized");
    assert_eq!(&p[3..5], &[0x12, 0x34], "StreamID");
    assert_eq!(&p[5..9], &[0; 4], "Digest, filled in by the digest step");
    assert_eq!(&p[9..11], &[0, 3], "Length is the data written, not the field passed");
    assert_eq!(&p[11..14], b"abc");
    // The spec asks for at least four zero bytes after the data.
    assert_eq!(&p[14..18], &[0; 4]);
}

#[test]
fn pack_takes_a_full_body_and_refuses_one_byte_more() {
    let full = [0x5a; RELAY_BODY_BYTES];
    let p = pack(&header(7), &full).expect("498 bytes fit");
    assert_eq!(&p[9..11], &[0x01, 0xf2]);
    assert_eq!(&p[11..], &full[..]);
    assert!(pack(&header(7), &[0; RELAY_BODY_BYTES + 1]).is_none());
}

#[test]
fn unpack_reads_back_what_pack_wrote() {
    let p = pack(&RelayHeader { command: 9, recognized: 0, stream: 0xbeef, length: 0 }, b"xy")
        .expect("fits");
    let h = unpack(&p);
    assert_eq!((h.command, h.recognized, h.stream, h.length), (9, 0, 0xbeef, 2));
    assert_eq!(body(&p), Some(&b"xy"[..]));
}

#[test]
fn body_refuses_a_length_past_the_cell_and_takes_one_at_its_end() {
    let mut p = [0u8; PAYLOAD_BYTES];
    p[9..11].copy_from_slice(&(RELAY_BODY_BYTES as u16).to_be_bytes());
    assert_eq!(body(&p).map(<[u8]>::len), Some(RELAY_BODY_BYTES));
    for length in [RELAY_BODY_BYTES as u16 + 1, 509, u16::MAX] {
        p[9..11].copy_from_slice(&length.to_be_bytes());
        assert!(body(&p).is_none(), "length {length}");
    }
}
