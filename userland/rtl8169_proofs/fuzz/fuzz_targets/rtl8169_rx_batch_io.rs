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

//! What rtl8169_rx_batch writes for the part and reads back: the RX
//! descriptors, and the reply the IPC shim of the server loop kept.

use super::*;

/// The one reply sent to `s` for `req`, its header one the client reads,
/// echoing the request and naming exactly the bytes sent: what it says,
/// a batch as net.core reads it, and the bytes after its status.
pub fn the_reply(s: u32, req: &Request) -> (Reply, usize) {
    let sent = replies();
    let [(to, reply)] = &sent[..] else { panic!("{} replies to one request", sent.len()) };
    assert_eq!(*to, s, "the reply goes to the asker");
    let head = decode_request(reply).expect("a header the client reads");
    assert_eq!((head.op, head.request_id), (req.op, req.request_id), "the request echoed");
    assert_eq!(head.payload_len as usize, reply.len() - RESP_HDR_LEN, "the bytes sent");
    let status = i32::from_le_bytes(reply[RESP_HDR_LEN..SHORT].try_into().unwrap());
    let got = match status {
        0 => Reply::Batch(batch_frames(&reply[SHORT..]).expect("a batch net.core reads whole")),
        _ => Reply::Status(status),
    };
    (got, reply.len() - SHORT)
}

/// The part writes `opts1` back into slot `i`.
pub fn put(va: u64, i: usize, opts1: u32) {
    // SAFETY: `i` is below RX_DESC_COUNT and `va` is the start of the
    // The rx_desc of Memory, RX_DESC_COUNT descriptors that outlive the run; no
    // part runs beside the driver, so the store races nothing.
    unsafe { desc_mut(va, i, Descriptor { opts1, opts2: 0, addr_lo: 0, addr_hi: 0 }) }
}

/// The opts1 of every slot as the ring holds it now.
pub fn ring(va: u64) -> Vec<u32> {
    // SAFETY: every `i` is below RX_DESC_COUNT and `va` is the start of the
    // The rx_desc of Memory, which outlives the run; nothing writes it meanwhile.
    (0..N).map(|i| unsafe { desc(va, i) }.opts1).collect()
}

/// The interrupt status the part raises before a request: a receive error,
/// or nothing.
pub fn raise(bar: &FakeBar, chip: Chip, rer: bool) {
    let (ev, isr) = (events_of(chip.ver), if rer { ISR_RER } else { 0 });
    if ev.wide {
        bar.present32(ev.isr, u32::from(isr))
    } else {
        bar.present16(ev.isr, isr)
    }
}

/// Every slot from `from` up to `cur` handed back to the part.
pub fn handed_back(va: u64, from: usize, cur: usize) {
    let (after, mut i) = (ring(va), from);
    while i != cur {
        assert_ne!(after[i] & DESC_OWN, 0, "slot {i} read and not handed back");
        i = (i + 1) % N;
    }
}
