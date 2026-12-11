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

//! Descriptors the part writes back round the ring between requests, an
//! interrupt error raised or not, and OP_RX_BATCH asked with any number by
//! either of two callers, answered by the rx_batch handler of the driver
//! gathering through recv_one. Never a panic; one reply a request, its
//! header echoing it and naming exactly the bytes sent; a batch net.core
//! batch_frames reads whole, every frame intact and in ring order, at most
//! BATCH_MAX_FRAMES of them and BATCH_MAX_BYTES; the same batch again for
//! the same caller and number; an error after frames owed to the next new
//! number, one before them answered at once; the ring past exactly the
//! slots read, each handed back to the part.

#![no_main]

use std::cell::RefCell;

use libfuzzer_sys::fuzz_target;
use nonos_devmodel::FakeBar;
use nonos_libc::{line_up_requests, replies};
use rtl8169_proofs::chip::Chip;
use rtl8169_proofs::constants::queue::{BUFFER_SIZE, RX_DESC_COUNT};
use rtl8169_proofs::constants::regs::ISR_RER;
use rtl8169_proofs::constants::regs::{DESC_FS, DESC_LEN_MASK, DESC_LS, DESC_OWN, DESC_RX_RES};
use rtl8169_proofs::constants::MAX_ETHERNET_FRAME;
use rtl8169_proofs::memory::{Memory, CHIP};
use rtl8169_proofs::net_reader::batch_frames;
use rtl8169_proofs::protocol::OP_RX_BATCH;
use rtl8169_proofs::protocol::{decode_request, Request, RESP_HDR_LEN, STATUS_LEN};
use rtl8169_proofs::protocol::{BATCH_MAX_BYTES, BATCH_MAX_FRAMES, E_AGAIN, E_INVAL, E_IO};
use rtl8169_proofs::queue::desc::{desc, desc_mut, Descriptor};
use rtl8169_proofs::regmap::events_of;
use rtl8169_proofs::server::handlers::rx_batch::{handle, Batches};

const RTL8125B: Chip = Chip::new(63, "RTL8125B", 0x641);
const N: usize = RX_DESC_COUNT;
const SHORT: usize = RESP_HDR_LEN + STATUS_LEN;

#[path = "rtl8169_rx_batch_model.rs"]
mod rtl8169_rx_batch_model;
use rtl8169_rx_batch_model::*;
#[path = "rtl8169_rx_batch_io.rs"]
mod rtl8169_rx_batch_io;
use rtl8169_rx_batch_io::*;

thread_local! {
    /// One window and one set of rings for every input: the buffers are
    /// only read, and every descriptor is written before a run reads it.
    static PART: (FakeBar, RefCell<Memory>, Vec<u8>) = {
        let mut mem = Memory::new();
        for (i, b) in mem.rx_buf.iter_mut().enumerate() {
            *b = (i * 7 + i / BUFFER_SIZE) as u8;
        }
        let slots = mem.rx_buf.clone();
        (FakeBar::new(0x100), RefCell::new(mem), slots)
    };
}

fuzz_target!(|data: &[u8]| PART.with(|p| run(data, &p.0, &mut p.1.borrow_mut(), &p.2)));

fn run(data: &[u8], bar: &FakeBar, mem: &mut Memory, slots: &[u8]) {
    let Some((&[pick], mut steps)) = data.split_first_chunk::<1>() else { return };
    let chip = if pick & 1 == 0 { CHIP } else { RTL8125B };
    let mut d = mem.driver_with(bar, chip);
    let va = d.rx.desc_va;
    // The part owns every slot until it writes one back.
    (0..N).for_each(|i| put(va, i, DESC_OWN | BUFFER_SIZE as u32));
    let (mut batches, mut model, mut wr, mut tx) =
        (Batches::default(), Handler::default(), 0, [0u8; 64]);

    for _ in 0..8 {
        let Some((&[ctl, s0, s1, k], rest)) = steps.split_first_chunk::<4>() else { break };
        let k = (usize::from(k) % (N + 1)).min(rest.len() / 4);
        let (written, rest) = rest.split_at(4 * k);
        steps = rest;
        for o in written.chunks_exact(4) {
            put(va, wr, opts(o));
            wr = (wr + 1) % N;
        }
        let rer = ctl & 8 != 0;
        raise(bar, chip, rer);
        let seq = u32::from(u16::from_le_bytes([s0, s1])).to_le_bytes();
        let body = [&[][..], &seq[..3], &seq][usize::from(ctl & 3) % 3];
        let s = if ctl & 4 != 0 { 9 } else { 7 };
        let (before, from) = (ring(va), d.rx.cur);
        let mut cur = from;
        let want = model.answer(s, body, || gathered(&before, slots, &mut cur, rer));

        line_up_requests(&[]);
        let req = Request {
            op: OP_RX_BATCH,
            flags: 0,
            request_id: u32::from(ctl),
            payload_len: body.len() as u32,
        };
        handle(s, &mut d, &req, body, &mut batches, &mut tx);
        let (got, bytes) = the_reply(s, &req);
        assert_eq!(got, want, "ctl {ctl:#x}");
        assert!(bytes <= BATCH_MAX_BYTES, "a batch past its byte bound");
        assert_eq!(d.rx.cur, cur, "the ring past exactly the slots read");
        handed_back(va, from, cur);
    }
}
