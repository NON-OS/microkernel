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

//! Whatever the part writes back into the advanced RX ring of the igb, handed to
//! a caller by the OP_RX_PACKET handler of the driver through a reply buffer
//! of any size: never a panic; one reply a request, never longer than its
//! buffer, its header echoing the request and naming exactly the bytes sent;
//! E_AGAIN while the head slot is not done; E_IO for a slot `consume` lets
//! go or a frame the buffer cannot hold whole; otherwise status 0, the
//! length, then exactly the frame bytes from its own slot and nothing past
//! them. Every slot taken goes back to the part through RDT.

#![no_main]

use igb_proofs::facts::regs::REG_RDT;
use igb_proofs::facts::rx::{RXDEXT_ERR_FRAME_ERR_MASK, RXD_STAT_DD, RXD_STAT_EOP};
use igb_proofs::memory::{Memory, RX_BUF_PHYS};
use igb_proofs::protocol::{decode_request, Request, E_AGAIN, E_IO, OP_RX_PACKET};
use igb_proofs::protocol::{RESP_HDR_LEN, RX_PAYLOAD_PREFIX_LEN, STATS_PAYLOAD_LEN, STATUS_LEN};
use igb_proofs::queue::layout::RxDesc;
use igb_proofs::server::handlers::rx_packet::handle;
use igb_proofs::sizes::ring::{RX_BUFFER_LEN, RX_BUFFER_POOL_BYTES, RX_DESC_COUNT};
use igb_proofs::sizes::MAX_ETHERNET_FRAME;
use libfuzzer_sys::fuzz_target;
use nonos_devmodel::FakeBar;
use nonos_libc::{line_up_requests, replies};

const N: usize = RX_DESC_COUNT;
/// Head, piecing and dropped, slots written, request flags, a size a round.
const HEAD: usize = 9;
/// status_error, then length: a constant written over the length spares it.
const DESC: usize = 6;

#[path = "igb_rx_model.rs"]
mod igb_rx_model;
use igb_rx_model::*;
#[path = "igb_rx_reply_model.rs"]
mod igb_rx_reply_model;
use igb_rx_reply_model::*;

fuzz_target!(|data: &[u8]| {
    let Some((head, rest)) = data.split_first_chunk::<HEAD>() else { return };
    let written = (usize::from(head[1]) % (N + 1)).min(rest.len() / DESC);
    let (descs, bytes) = rest.split_at(written * DESC);
    let mut mem = Memory::new();
    for (slot, d) in mem.rx.iter_mut().zip(descs.chunks_exact(DESC)) {
        let staterr = u32::from_le_bytes([d[0], d[1], d[2], d[3]]);
        *slot = RxDesc { buffer_addr: !0, staterr, length: length(d[4], d[5]), vlan: 0xFFFF };
    }
    // The rest of the input, repeated, in a pool sized as the grant is.
    let pool = RX_BUFFER_POOL_BYTES;
    let mut buf: Box<[u8]> = match bytes.len() {
        0 => vec![0; pool].into(),
        n => bytes.repeat(pool / n + 1)[..pool].into(),
    };
    let bar = FakeBar::new(0x10000);
    let mut driver = mem.driver(&bar);
    driver.rx = mem.rx_ring_over(&mut buf);
    let rx = &mut driver.rx;
    (rx.head, rx.piecing) = (u16::from(head[0]) % N as u16, head[0] & 0x80 != 0);
    rx.dropped = if head[0] & 0x40 != 0 { u32::MAX - 1 } else { 0 };
    let mut model =
        Model { head: rx.head, piecing: rx.piecing, dropped: rx.dropped, seen: *mem.rx };
    let flags = u16::from(head[2]);
    let req = Request { op: OP_RX_PACKET, flags, request_id: 0x0102_0304, payload_len: 0 };

    for size in head[3..].chunks_exact(2) {
        let size = reply_size(size[0], size[1]);
        let mut tx = vec![0xA5; size];
        line_up_requests(&[]);
        bar.present32(REG_RDT, UNSET);
        let (at, done) = (model.head, model.done());
        handle(ASKER, &mut driver, &req, &mut tx);
        let (status, after) = the_reply(&req, size);
        if !done {
            assert_eq!((status, after.len()), (E_AGAIN, 0), "nothing done, nothing taken");
            assert_eq!(bar.wrote32(REG_RDT), UNSET, "no slot handed back");
            continue;
        }
        let len = usize::from(model.step(&mem, at));
        assert_eq!(bar.wrote32(REG_RDT), u32::from(at), "the slot taken is handed back");
        if len == 0 || BODY + len > size {
            assert_eq!((status, after.len()), (E_IO, 0), "a frame not handed up is refused");
            continue;
        }
        assert_eq!(status, 0, "a whole frame that fits is handed up");
        let slot = &buf[usize::from(at) * RX_BUFFER_LEN..][..len];
        assert_eq!(after[..RX_PAYLOAD_PREFIX_LEN], (len as u32).to_le_bytes(), "its length");
        assert_eq!(&after[RX_PAYLOAD_PREFIX_LEN..], slot, "then its own bytes, none past them");
    }
    let rx = &driver.rx;
    assert_eq!((rx.head, rx.piecing, rx.dropped), (model.head, model.piecing, model.dropped));
});
