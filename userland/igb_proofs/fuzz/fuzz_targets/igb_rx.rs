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

//! Whatever the part writes back into the igb advanced RX ring and buffers,
//! through the `consume` of the driver, `rx_wb::parse` and `take_batch`: no
//! panic; a slot taken only with DD, in ring order, rearmed with its own
//! buffer; a frame only from a whole, error-free descriptor not ending a split
//! frame, 1..=MAX_ETHERNET_FRAME bytes of its own slot, any other slot counted
//! dropped; a batch net.core reads, inside the limits of the caller.

#![no_main]

use igb_proofs::facts::rx::{RXDEXT_ERR_FRAME_ERR_MASK, RXD_STAT_DD, RXD_STAT_EOP};
use igb_proofs::memory::{Memory, RX_BUF_PHYS};
use igb_proofs::net_reader::batch_frames;
use igb_proofs::queue::layout::RxDesc;
use igb_proofs::sizes::ring::{RX_BUFFER_LEN, RX_BUFFER_POOL_BYTES, RX_DESC_COUNT};
use igb_proofs::sizes::MAX_ETHERNET_FRAME;
use libfuzzer_sys::fuzz_target;

const N: usize = RX_DESC_COUNT;
/// Head, piecing and dropped, ops and frame limit, byte limit, slots written.
const HEAD: usize = 5;
/// status_error, then length: a constant written over the length spares it.
const DESC: usize = 6;

/// High byte 0xFF or 0xFE: within 128 of the frame bound or the end of the buffer,
/// where coverage alone rarely lands; any other pair is the raw word.
fn length(lo: u8, hi: u8) -> u16 {
    let near = |edge: usize| (edge as i32 + i32::from(lo as i8)) as u16;
    match hi {
        0xFF => near(MAX_ETHERNET_FRAME),
        0xFE => near(RX_BUFFER_LEN),
        _ => u16::from_le_bytes([lo, hi]),
    }
}

/// The documented reading of the ring, slot by slot.
struct Model {
    head: u16,
    piecing: bool,
    dropped: u32,
    seen: [RxDesc; N],
}

impl Model {
    fn done(&self) -> bool {
        self.seen[self.head as usize].staterr & RXD_STAT_DD != 0
    }

    /// The length `consume` owes for slot `idx`; checks the slot was rearmed.
    fn step(&mut self, mem: &Memory, idx: u16) -> u16 {
        assert_eq!(idx, self.head, "slots are taken in ring order");
        let (s, n) = (self.seen[idx as usize].staterr, self.seen[idx as usize].length);
        assert_ne!(s & RXD_STAT_DD, 0, "only a done slot is taken");
        let eop = s & RXD_STAT_EOP != 0;
        let whole = eop && !self.piecing && s & RXDEXT_ERR_FRAME_ERR_MASK == 0;
        let len = u16::from(whole && n != 0 && n as usize <= MAX_ETHERNET_FRAME) * n;
        self.piecing = !eop;
        self.dropped = self.dropped.saturating_add(u32::from(len == 0));
        let now = mem.rx[idx as usize];
        let own = RX_BUF_PHYS + u64::from(idx) * RX_BUFFER_LEN as u64;
        assert_eq!((now.buffer_addr, now.staterr, now.length, now.vlan), (own, 0, 0, 0));
        self.seen[idx as usize] = now;
        self.head = (self.head + 1) % N as u16;
        len
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((head, rest)) = data.split_first_chunk::<HEAD>() else { return };
    let written = (usize::from(head[4]) % (N + 1)).min(rest.len() / DESC);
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
    let mut rx = mem.rx_ring_over(&mut buf);
    (rx.head, rx.piecing) = (u16::from(head[0]) % N as u16, head[0] & 0x80 != 0);
    rx.dropped = if head[0] & 0x40 != 0 { u32::MAX - 1 } else { 0 };
    let mut model =
        Model { head: rx.head, piecing: rx.piecing, dropped: rx.dropped, seen: *mem.rx };
    let max_frames = usize::from(head[1] & 0x1f);
    let max_bytes = usize::from(u16::from_le_bytes([head[2], head[3]])) * 2;

    for round in 0..3 {
        if head[1] & (0x20 << round) != 0 {
            match rx.consume() {
                None => assert!(!model.done(), "a done slot is not left behind"),
                Some((idx, len)) => assert_eq!(len, model.step(&mem, idx)),
            }
        } else {
            let mut gave = Vec::new();
            let got = rx.take_batch(max_frames, max_bytes, |i| gave.push(i));
            let mut want = Vec::new();
            for &idx in &gave {
                let len = model.step(&mem, idx) as usize;
                if len != 0 {
                    want.push(buf[idx as usize * RX_BUFFER_LEN..][..len].to_vec());
                }
            }
            let used = 4 + want.iter().map(|f| 4 + f.len()).sum::<usize>();
            let full = want.len() >= max_frames || used + 4 + MAX_ETHERNET_FRAME > max_bytes;
            assert!(gave.len() == N || full || !model.done(), "stopped with room and a frame");
            match got {
                None => assert!(want.is_empty(), "frames taken are handed up"),
                Some(body) => {
                    assert!(body.len() <= max_bytes && want.len() <= max_frames);
                    assert_eq!(batch_frames(&body).expect("net.core reads it whole"), want);
                }
            }
        }
        assert_eq!((rx.head, rx.piecing, rx.dropped), (model.head, model.piecing, model.dropped));
    }
});
