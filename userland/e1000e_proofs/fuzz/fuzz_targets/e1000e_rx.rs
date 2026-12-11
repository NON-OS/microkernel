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

//! Whatever the part writes back into the e1000e legacy RX ring and its
//! buffers, run through the `consume` of the driver and `take_batch`: never a
//! panic; a slot taken only once DD is set, in ring order, and cleared; a
//! frame handed up only from a whole, error-free descriptor that does not end
//! a split frame, 1..=MAX_ETHERNET_FRAME bytes of its own slot; a batch
//! net.core reads, inside the limits of the caller, stopped only for a reason.

#![no_main]

use e1000e_proofs::constants::queue::{RX_BUFFER_LEN, RX_DESC_COUNT};
use e1000e_proofs::constants::queue::{RX_STATUS_DD, RX_STATUS_EOP};
use e1000e_proofs::constants::MAX_ETHERNET_FRAME;
use e1000e_proofs::memory::Memory;
use e1000e_proofs::net_reader::batch_frames;
use e1000e_proofs::queue::layout::RxDesc;
use libfuzzer_sys::fuzz_target;

const N: usize = RX_DESC_COUNT;
/// Head and piecing, ops and frame limit, byte limit, descriptors written.
const HEAD: usize = 5;
/// Status, errors, length: a constant written over the length spares status.
const DESC: usize = 4;

#[path = "e1000e_rx_model.rs"]
mod e1000e_rx_model;
use e1000e_rx_model::*;

fuzz_target!(|data: &[u8]| {
    let Some((head, rest)) = data.split_first_chunk::<HEAD>() else { return };
    let written = (usize::from(head[4]) % (N + 1)).min(rest.len() / DESC);
    let (descs, bytes) = rest.split_at(written * DESC);
    let mut mem = Memory::new();
    for (slot, d) in mem.rx.iter_mut().zip(descs.chunks_exact(DESC)) {
        (slot.status, slot.errors, slot.length) = (d[0], d[1], length(d[2], d[3]));
    }
    // The buffers hold the rest of the input, repeated.
    if !bytes.is_empty() {
        let n = mem.rx_buf.len();
        mem.rx_buf.copy_from_slice(&bytes.repeat(n / bytes.len() + 1)[..n]);
    }
    let mut rx = mem.rx_ring();
    (rx.head, rx.piecing) = (u16::from(head[0]) % N as u16, head[0] & 0x80 != 0);
    let mut model = Model { head: rx.head, piecing: rx.piecing, seen: *mem.rx };
    let max_frames = usize::from(head[1] & 0x1f);
    let max_bytes = usize::from(u16::from_le_bytes([head[2], head[3]])) * 2;

    for round in 0..3 {
        if head[1] & (0x20 << round) != 0 {
            match rx.consume() {
                None => assert!(!model.done(), "a done slot is not left behind"),
                Some((idx, len)) => {
                    assert_eq!(len, model.step(&mem, idx));
                    assert!(len as usize <= RX_BUFFER_LEN, "the copy stays in the slot");
                }
            }
        } else {
            let mut gave = Vec::new();
            let got = rx.take_batch(max_frames, max_bytes, |i| gave.push(i));
            let mut want = Vec::new();
            for &idx in &gave {
                let len = model.step(&mem, idx) as usize;
                if len != 0 {
                    want.push(mem.rx_buf[idx as usize * RX_BUFFER_LEN..][..len].to_vec());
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
        assert_eq!((rx.head, rx.piecing), (model.head, model.piecing));
    }
});
