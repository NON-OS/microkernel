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

//! Whatever the part writes back into the RX ring, handed to a caller by the
//! the OP_RX_PACKET handler of e1000e driver through a reply buffer of any size:
//! never a panic; one reply a request, never longer than its buffer, its
//! header echoing the request and naming exactly the bytes sent; E_AGAIN
//! while the head slot is not done; E_IO for a slot `consume` lets go or a
//! frame the buffer cannot hold whole; otherwise status 0, the length, then
//! exactly the frame bytes from its own slot and nothing past them. Every
//! slot taken goes back to the part through RDT.

#![no_main]

use e1000e_proofs::constants::queue::{RX_BUFFER_LEN, RX_DESC_COUNT, RX_STATUS_DD, RX_STATUS_EOP};
use e1000e_proofs::constants::regs::REG_RDT;
use e1000e_proofs::constants::{Family, MAX_ETHERNET_FRAME};
use e1000e_proofs::memory::Memory;
use e1000e_proofs::protocol::{decode_request, Request, E_AGAIN, E_IO, OP_RX_PACKET};
use e1000e_proofs::protocol::{RESP_HDR_LEN, RX_PAYLOAD_PREFIX_LEN, STATS_PAYLOAD_LEN, STATUS_LEN};
use e1000e_proofs::queue::layout::RxDesc;
use e1000e_proofs::server::handlers::rx_packet::handle;
use libfuzzer_sys::fuzz_target;
use nonos_devmodel::FakeBar;
use nonos_libc::{line_up_requests, replies};

const N: usize = RX_DESC_COUNT;
/// Head and piecing, slots written, request flags, then a reply size a round.
const HEAD: usize = 9;
/// Status, errors, length: a constant written over the length spares status.
const DESC: usize = 4;

#[path = "e1000e_rx_model.rs"]
mod e1000e_rx_model;
use e1000e_rx_model::*;
#[path = "e1000e_rx_reply_model.rs"]
mod e1000e_rx_reply_model;
use e1000e_rx_reply_model::*;

fuzz_target!(|data: &[u8]| {
    let Some((head, rest)) = data.split_first_chunk::<HEAD>() else { return };
    let written = (usize::from(head[1]) % (N + 1)).min(rest.len() / DESC);
    let (descs, bytes) = rest.split_at(written * DESC);
    let mut mem = Memory::new();
    for (slot, d) in mem.rx.iter_mut().zip(descs.chunks_exact(DESC)) {
        (slot.status, slot.errors, slot.length) = (d[0], d[1], length(d[2], d[3]));
    }
    if !bytes.is_empty() {
        let n = mem.rx_buf.len();
        mem.rx_buf.copy_from_slice(&bytes.repeat(n / bytes.len() + 1)[..n]);
    }
    let bar = FakeBar::new(0x10000);
    let mut driver = mem.driver(&bar, Family::I82574, 0x10D3);
    let rx = &mut driver.rx;
    (rx.head, rx.piecing) = (u16::from(head[0]) % N as u16, head[0] & 0x80 != 0);
    let mut model = Model { head: rx.head, piecing: rx.piecing, seen: *mem.rx };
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
        let slot = &mem.rx_buf[usize::from(at) * RX_BUFFER_LEN..][..len];
        assert_eq!(after[..RX_PAYLOAD_PREFIX_LEN], (len as u32).to_le_bytes(), "its length");
        assert_eq!(&after[RX_PAYLOAD_PREFIX_LEN..], slot, "then its own bytes, none past them");
    }
    assert_eq!((driver.rx.head, driver.rx.piecing), (model.head, model.piecing));
});
