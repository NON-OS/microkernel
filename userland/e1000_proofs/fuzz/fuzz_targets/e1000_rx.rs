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

//! Whatever the part writes back into the legacy RX ring and its buffers, run
//! through the `consume` of the driver and `take_batch`: never a panic; a slot
//! taken only once DD is set, in ring order, and cleared; a frame handed up
//! only from a whole, error-free descriptor that does not end a split frame,
//! 1..=MAX_ETHERNET_FRAME bytes, all of them its own slot; a batch inside
//! the caller frame and byte limits that stops only for a reason. Before any
//! round the stack may ask for the link with any speed and duplex, up or
//! down: the console says it only when it is not the state last said, a
//! down that names its cause, an up with its speed and duplex; asking moves
//! nothing of the ring.

#![no_main]

use e1000_proofs::batch_ring::{body_frames, Ring};
use e1000_proofs::constants::queue::{RX_BUFFER_LEN, RX_DESC_COUNT, RX_STATUS_DD, RX_STATUS_EOP};
use e1000_proofs::constants::status::{STATUS_FD, STATUS_LU};
use e1000_proofs::constants::MAX_ETHERNET_FRAME;
use e1000_proofs::queue::layout::RxDesc;
use e1000_proofs::report;
use e1000_proofs::shim::take_logged;
use libfuzzer_sys::fuzz_target;

const N: usize = RX_DESC_COUNT;
/// Head and piecing, ops and frame limit, byte limit, descriptors written,
/// then the link: which rounds ask and whether it is up, the speed of each,
/// and its duplex.
const HEAD: usize = 8;

const DOWN: &str =
    "driver.e1000: link down: the cable is out, or nothing answers at its other end\n";

thread_local! {
    /// The state the driver last said, kept by it for the whole run.
    static SAID: core::cell::Cell<Option<bool>> = const { core::cell::Cell::new(None) };
}

/// The stack asks for the link at `status`: one line exactly when it is not
/// the state last said.
fn ask_link(status: u32) {
    let up = status & STATUS_LU != 0;
    report::link(status);
    let lines = take_logged();
    if SAID.with(|s| s.replace(Some(up))) == Some(up) {
        return assert!(lines.is_empty(), "the same state said twice: {lines:?}");
    }
    assert_eq!(lines.len(), 1, "one line a change: {lines:?}");
    if !up {
        return assert_eq!(lines[0], DOWN);
    }
    let speed = ["10", "100", "1000", "1000"][(status >> 6 & 3) as usize];
    let duplex = if status & STATUS_FD != 0 { "full" } else { "half" };
    assert_eq!(lines[0], format!("driver.e1000: link up {speed} Mb/s {duplex} duplex\n"));
}
/// Status, errors, length: a constant written over the length spares status.
const DESC: usize = 4;

#[path = "e1000_rx_model.rs"]
mod e1000_rx_model;
use e1000_rx_model::*;

fuzz_target!(|data: &[u8]| {
    let Some((head, rest)) = data.split_first_chunk::<HEAD>() else { return };
    let written = (usize::from(head[4]) % (N + 1)).min(rest.len() / DESC);
    let (descs, bytes) = rest.split_at(written * DESC);
    let mut ring = Ring::new();
    for (i, d) in descs.chunks_exact(DESC).enumerate() {
        ring.write_back(i as u16, length(d[2], d[3]), d[0], d[1]);
    }
    ring.fill(bytes);
    let (start, piecing) = (u16::from(head[0]) % N as u16, head[0] & 0x80 != 0);
    (ring.rx().head, ring.rx().piecing) = (start, piecing);
    let seen = core::array::from_fn(|i| ring.desc(i as u16));
    let mut model = Model { head: start, piecing, seen };
    let max_frames = usize::from(head[1] & 0x1f);
    let max_bytes = usize::from(u16::from_le_bytes([head[2], head[3]])) * 2;

    let _ = take_logged();
    for round in 0..3 {
        if head[5] >> round & 1 != 0 {
            let (rx_head, rx_piecing) = (ring.rx().head, ring.rx().piecing);
            let up = if head[5] >> (3 + round) & 1 != 0 { STATUS_LU } else { 0 };
            let speed = u32::from(head[6] >> (2 * round) & 3) << 6;
            let fd = u32::from(head[7] >> round & 1) * STATUS_FD;
            ask_link(up | speed | fd);
            assert_eq!(
                (ring.rx().head, ring.rx().piecing),
                (rx_head, rx_piecing),
                "the ring moved"
            );
        }
        if head[1] & (0x20 << round) != 0 {
            match ring.rx().consume() {
                None => assert!(!model.done(), "a done slot is not left behind"),
                Some((idx, len)) => {
                    assert_eq!(len, model.step(&ring, idx));
                    assert!(len as usize <= RX_BUFFER_LEN, "the copy stays in the slot");
                }
            }
        } else {
            let mut gave = Vec::new();
            let got = ring.rx().take_batch(max_frames, max_bytes, |i| gave.push(i));
            let mut want = Vec::new();
            for &idx in &gave {
                let len = model.step(&ring, idx) as usize;
                if len != 0 {
                    want.push(ring.slot(idx)[..len].to_vec());
                }
            }
            let used = 4 + want.iter().map(|f| 4 + f.len()).sum::<usize>();
            let full = want.len() >= max_frames || used + 4 + MAX_ETHERNET_FRAME > max_bytes;
            assert!(gave.len() == N || full || !model.done(), "stopped with room and a frame");
            match got {
                None => assert!(want.is_empty(), "frames taken are handed up"),
                Some(body) => {
                    assert!(body.len() <= max_bytes && want.len() <= max_frames);
                    assert_eq!(body_frames(&body).expect("a body net.core reads"), want);
                }
            }
        }
        assert_eq!((ring.rx().head, ring.rx().piecing), (model.head, model.piecing));
    }
});
