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

//! Packets written through the ring frame back into the same packets from
//! every start position and every split of the ring between two packets;
//! a header that overruns what was written, or a word that is no header,
//! is refused with where it lies.

use nonos_amdgpu::ring::{encode, frames, opcode, Frame, FrameError, Header, Pm4Error, Ring, RingError, BODY_MAX};

fn header(op: u8) -> Header {
    Header { opcode: op, body: 0, compute: false, predicate: false }
}

fn walk(ring: &Ring, buf: &[u32]) -> Result<Vec<Frame>, FrameError> {
    let mut out = Vec::new();
    frames(ring, buf, |f| out.push(f))?;
    Ok(out)
}

#[test]
fn two_packets_frame_back_from_every_position() {
    let size = 16u32;
    for start in 0..size {
        for a in 1..size - 2 {
            for b in 1..size - 2 - a {
                let mut buf = vec![0u32; size as usize];
                let mut ring = Ring::new(size).expect("size");
                if start > 0 {
                    ring.write(&mut buf, &[&vec![0; start as usize]]).expect("room");
                    ring.retire(start).expect("retire");
                }
                let first: Vec<u32> = (0..a).collect();
                let second: Vec<u32> = (0..b).map(|i| 0xB0 + i).collect();
                ring.packet(&mut buf, header(opcode::WRITE_DATA), &first).expect("room");
                ring.packet(&mut buf, header(opcode::RELEASE_MEM), &second).expect("room");
                let got = walk(&ring, &buf).expect("frames");
                let want_second_at = (start + 1 + a) % size;
                assert_eq!(got.len(), 2);
                assert_eq!((got[0].at, got[0].header.opcode, got[0].header.body), (start, opcode::WRITE_DATA, a));
                assert_eq!((got[1].at, got[1].header.opcode, got[1].header.body), (want_second_at, opcode::RELEASE_MEM, b));
                for i in 0..b {
                    assert_eq!(buf[((want_second_at + 1 + i) % size) as usize], 0xB0 + i);
                }
            }
        }
    }
}

#[test]
fn a_header_counting_past_the_write_pointer_is_truncated() {
    let mut buf = vec![0u32; 8];
    let mut ring = Ring::new(8).expect("size");
    let lying = encode(Header { body: 5, ..header(opcode::NOP) }).expect("header");
    ring.write(&mut buf, &[&[lying, 1, 2]]).expect("room");
    assert_eq!(walk(&ring, &buf), Err(FrameError::Truncated { at: 0, body: 5, left: 2 }));
}

#[test]
fn a_word_that_is_no_header_is_named_with_its_index() {
    let mut buf = vec![0u32; 8];
    let mut ring = Ring::new(8).expect("size");
    ring.packet(&mut buf, header(opcode::NOP), &[0]).expect("room");
    ring.write(&mut buf, &[&[0x8000_0000]]).expect("room");
    let error = Pm4Error::NotType3 { packet_type: 2 };
    assert_eq!(walk(&ring, &buf), Err(FrameError::Header { at: 2, error }));
    assert_eq!(frames(&ring, &buf[..4], |_| ()), Err(FrameError::BufferSize { have: 4, want: 8 }));
}

#[test]
fn a_packet_that_cannot_be_framed_is_not_written() {
    let mut buf = vec![0u32; 8];
    let mut ring = Ring::new(8).expect("size");
    assert_eq!(ring.packet(&mut buf, header(opcode::NOP), &[]), Err(RingError::Packet(Pm4Error::BodyEmpty)));
    let long = vec![0u32; BODY_MAX + 1];
    assert_eq!(ring.packet(&mut buf, header(opcode::NOP), &long), Err(RingError::Packet(Pm4Error::BodyTooLong { len: BODY_MAX + 1 })));
    assert_eq!(ring.packet(&mut buf, header(opcode::NOP), &[0; 7]), Err(RingError::Full { need: 8, free: 7 }));
    assert_eq!((ring.wptr(), ring.used()), (0, 0));
}
