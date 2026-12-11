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

//! rx_fill::fill over RxRing::consume, round after round of any completions
//! the device writes, every pool byte marked by its slot and offset. Checked
//! against the rule of the driver: taken only while the gen is that of the ring; another
//! queue or slot than the one after the held-back descriptor is stray, posts
//! nothing; a whole, error-free frame of 14 to 1514 bytes is copied from that
//! slot, posted again; anything else is dropped, posted again.

#![no_main]

use std::cell::RefCell;
use std::ptr::{read_volatile, write_volatile};

use libfuzzer_sys::fuzz_target;
use vmxnet3_proofs::bench::Bench;
use vmxnet3_proofs::constants::ring::*;
use vmxnet3_proofs::protocol::{BATCH_MAX_BYTES, BATCH_MAX_FRAMES};
use vmxnet3_proofs::queue::{desc::Comp, RxRing};
use vmxnet3_proofs::rx_fill::fill;

#[path = "vmxnet3_rx_rule.rs"]
mod vmxnet3_rx_rule;
use vmxnet3_rx_rule::rule;

/// Different for each of the 32 slots at any one offset.
fn mark(slot: usize, off: usize) -> u8 {
    ((slot * 37 + off * 11 + (off >> 8) * 3) % 255) as u8
}

thread_local! {
    /// The driver writes descriptors and completions only, never the pool,
    /// so the pool is marked once; the rings are reset for every input.
    static BENCH: RefCell<Bench> = RefCell::new({
        let mut b = Bench::new();
        b.rx.iter_mut().enumerate().for_each(|(i, x)| *x = mark(i / BUFFER_LEN, i % BUFFER_LEN));
        b
    });
}

fn round(rx: &mut RxRing, ctl: u8, words: &[u8]) {
    let ring = RX_RING as u16;
    for (j, e) in words.chunks_exact(16).enumerate() {
        let w: Vec<u32> = e.chunks(4).map(|b| u32::from_le_bytes(b.try_into().unwrap())).collect();
        let mut c = Comp { d0: w[0], d1: w[1], d2: w[2], d3: w[3] };
        let at = (usize::from(rx.comp_next) + j) % RX_COMP;
        if ctl & 0x80 != 0 {
            // The gen this position needs, and the slot due if all before it are.
            let gen = rx.comp_gen ^ u32::from(usize::from(rx.comp_next) + j >= RX_COMP);
            c.d3 = c.d3 & !(1 << COMP_GEN_SHIFT) | gen << COMP_GEN_SHIFT;
            let slot = u32::from((rx.fill + 1 + j as u16) % ring);
            c.d0 = c.d0 & !(COMP_IDX_MASK | RCD_RQID_MASK << RCD_RQID_SHIFT) | slot;
        }
        // SAFETY: `at` < RX_COMP, and comp_va is the control grant of the bench at
        // RX_COMP_OFF, which holds RX_COMP completions and outlives `rx`.
        unsafe { write_volatile(rx.comp(at as u16), c) };
    }
    // SAFETY: as above, for every i < RX_COMP.
    let snap: Vec<Comp> =
        (0..RX_COMP).map(|i| unsafe { read_volatile(rx.comp(i as u16)) }).collect();
    let (want, state) = rule(rx, &snap);
    let (old_fill, body) = (rx.fill, fill(rx));
    assert_eq!([rx.comp_next as u32, rx.comp_gen, rx.fill as u32, rx.gen], state);
    for slot in (0..RX_RING as u16).map(|k| (old_fill + k) % ring).take_while(|&s| s != rx.fill) {
        // SAFETY: slot < RX_RING, and ring_va is ring 0 inside the grant.
        let d = unsafe { read_volatile(rx.desc(slot)) };
        assert_eq!((d.addr, d.d2 & LEN_MASK), (rx.buffer_dev(slot), BUFFER_LEN as u32));
    }
    let Some(body) = body else { return assert!(want.is_empty(), "frames left behind") };
    assert!(body.len() <= BATCH_MAX_BYTES && want.len() <= BATCH_MAX_FRAMES);
    assert_eq!(body[..4], (want.len() as u32).to_le_bytes(), "frame count");
    let mut at = 4;
    for &(slot, len) in &want {
        assert_eq!(body[at..at + 4], (len as u32).to_le_bytes(), "frame length");
        let from_slot = (0..len).all(|o| body[at + 4 + o] == mark(slot.into(), o));
        assert!(from_slot, "a frame of {len} not copied from slot {slot}");
        at += 4 + len;
    }
    assert_eq!(at, body.len(), "bytes after the last frame");
}

fuzz_target!(|data: &[u8]| {
    BENCH.with_borrow_mut(|bench| {
        let mut d = bench.driver();
        d.rx.reset();
        let mut rest = data;
        while let Some((&ctl, tail)) = rest.split_first() {
            let n = (usize::from(ctl & 0x7F) % (RX_COMP + 1) * 16).min(tail.len() / 16 * 16);
            round(&mut d.rx, ctl, &tail[..n]);
            rest = &tail[n..];
        }
    });
});
