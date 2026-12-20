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

//! The receive handler against what the part writes: a descriptor that is
//! split, errored, empty or longer than a frame answers E_IO and its slot is
//! handed back; a good frame is copied out whole behind its length; and RDT
//! only ever names a slot already copied out, never one past it.

use super::memory::Memory;
use super::model::window;
use super::serve::{ask, serve, status};
use crate::constants::queue::{RX_BUFFER_LEN, RX_DESC_COUNT, RX_STATUS_DD, RX_STATUS_EOP};
use crate::constants::regs::REG_RDT;
use crate::protocol::{E_AGAIN, E_IO, OP_RX_PACKET, RESP_HDR_LEN, STATUS_LEN};
use crate::queue::layout::RxDesc;

const DONE: u8 = RX_STATUS_DD | RX_STATUS_EOP;
/// The tail at the last descriptor, every slot handed to the part.
const LAST: u32 = RX_DESC_COUNT as u32 - 1;

fn written(status: u8, errors: u8, length: u16) -> RxDesc {
    RxDesc { status, errors, length, ..RxDesc::default() }
}

#[test]
fn hostile_descriptors_answer_io_and_their_slots_go_back() {
    let bar = window();
    let mut mem = Memory::new();
    let mut d = mem.driver(&bar);
    let cases = [(RX_STATUS_DD, 0, 60), (DONE, 1, 60), (DONE, 0x80, 60), (DONE, 0, 0)];
    let long = [(DONE, 0, 1515), (DONE, 0, 2048), (DONE, 0, 0xFFFF)];
    for (i, (s, e, len)) in cases.into_iter().chain(long).enumerate() {
        mem.rx[i] = written(s, e, len);
        let got = serve(&mut d, &[ask(OP_RX_PACKET, &[])]);
        assert_eq!(status(&got[0].1), E_IO, "case {i}");
        assert_eq!(bar.wrote32(REG_RDT), i as u32, "slot {i} handed back");
        assert_eq!(mem.rx[i].status, 0, "and cleared for the part");
    }
}

#[test]
fn a_good_frame_is_copied_out_whole_before_its_slot_goes_back() {
    let bar = window();
    bar.present32(REG_RDT, LAST);
    let mut mem = Memory::new();
    let mut d = mem.driver(&bar);
    let idle = serve(&mut d, &[ask(OP_RX_PACKET, &[])]);
    assert_eq!((status(&idle[0].1), bar.wrote32(REG_RDT)), (E_AGAIN, LAST), "nothing yet");
    for (slot, len) in [(0, 1514), (1, 14)] {
        let fill = 0x5A + slot as u8;
        mem.rx_buf[slot * RX_BUFFER_LEN..][..len].fill(fill);
        mem.rx[slot] = written(DONE, 0, len as u16);
        let got = serve(&mut d, &[ask(OP_RX_PACKET, &[])]);
        let body = &got[0].1[RESP_HDR_LEN + STATUS_LEN..];
        assert_eq!(status(&got[0].1), 0);
        assert_eq!(body[..4], (len as u32).to_le_bytes(), "the length leads");
        assert_eq!(body[4..], vec![fill; len][..], "then the whole frame, nothing more");
        assert_eq!(bar.wrote32(REG_RDT), slot as u32, "the slot just copied, not past it");
    }
}

/// A frame longer than one buffer arrives as a piece without EOP and then
/// its tail with EOP. Neither goes up: the tail is not a frame of its own,
/// whatever it holds. A whole frame after it does.
#[test]
fn the_tail_of_a_split_frame_is_not_a_frame() {
    let bar = window();
    let mut mem = Memory::new();
    let mut d = mem.driver(&bar);
    mem.rx[0] = written(RX_STATUS_DD, 0, RX_BUFFER_LEN as u16);
    mem.rx[1] = written(RX_STATUS_DD, 0, RX_BUFFER_LEN as u16);
    mem.rx_buf[2 * RX_BUFFER_LEN..][..60].fill(0x77);
    mem.rx[2] = written(DONE, 0, 60);
    mem.rx_buf[3 * RX_BUFFER_LEN..][..64].fill(0x42);
    mem.rx[3] = written(DONE, 0, 64);
    let asks: Vec<_> = (0..4).map(|_| ask(OP_RX_PACKET, &[])).collect();
    let got = serve(&mut d, &asks);
    let codes: Vec<i32> = got.iter().map(|(_, r)| status(r)).collect();
    assert_eq!(
        codes,
        [E_IO, E_IO, E_IO, 0],
        "the two pieces and the tail let go, the next frame taken"
    );
    assert_eq!(got[3].1[RESP_HDR_LEN + STATUS_LEN + 4..], [0x42; 64][..]);
    assert_eq!(bar.wrote32(REG_RDT), 3, "every slot handed back");
}

/// A reply buffer with no room for the frame the part wrote: the frame is
/// refused with E_IO and its slot handed back, and no reply ever names more
/// bytes than the buffer holds.
#[test]
fn a_frame_the_reply_buffer_cannot_hold_is_refused_not_overrun() {
    use crate::protocol::{Request, RX_PAYLOAD_PREFIX_LEN};
    let bar = window();
    let mut mem = Memory::new();
    let mut d = mem.driver(&bar);
    mem.rx_buf[..1514].fill(0x5A);
    mem.rx[0] = written(DONE, 0, 1514);
    let room = RESP_HDR_LEN + STATUS_LEN + RX_PAYLOAD_PREFIX_LEN + 100;
    let mut tx = vec![0u8; room];
    let req = Request { op: OP_RX_PACKET, flags: 0, request_id: 9, payload_len: 0 };
    let _ = nonos_libc::replies();
    crate::server::handlers::rx_packet::handle(7, &mut d, &req, &mut tx);
    let sent = nonos_libc::replies();
    let (_, reply) = sent.last().expect("a reply");
    assert!(reply.len() <= room, "a reply of {} bytes from a {room}-byte buffer", reply.len());
    assert_eq!(status(reply), E_IO);
    assert_eq!(bar.wrote32(REG_RDT), 0, "the slot handed back");
}
