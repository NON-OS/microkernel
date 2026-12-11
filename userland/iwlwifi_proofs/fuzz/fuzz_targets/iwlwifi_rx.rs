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

//! Whatever the firmware writes on the receive side, run through the
//! the `Dev::drain` of driver in each CSR layout (AX210 `V1`, BZ `V2`, 22000
//! `Gen2`): the entries of the used ring (any buffer id, any flags), the closed
//! index (any 16 bits) and the receive buffers (packets of any length word,
//! command, group and sequence, one or several to a buffer). Every packet
//! the drain hands on that is a frame notification (`REPLY_RX_MPDU_CMD`) is
//! then read by both of its readers, `rx_data::parse` (the join and the
//! link) and `rx_frame::parse` (the scan), as the routes do.
//!
//! After every drain nothing has panicked; the packets handed on are exactly
//! those the documented reading gives (`iwlwifi_rx_model`): at most a pass of
//! buffers, a bad id counted and skipped, the pieces of a fragmented frame
//! dropped, each length word held to its buffer; the drain stops when the
//! handler says so; every buffer taken is wiped before it goes back. Each
//! frame either reader hands up is the reading of the one Linux gives
//! (`iwlwifi_rx_frame_model`), made only of bytes inside the frame the
//! descriptor bounds, inside the packet, or refused.

#![no_main]

use iwlwifi_proofs::gen3::cmds::REPLY_RX_MPDU_CMD;
use iwlwifi_proofs::gen3::csr::CsrLayout;
use iwlwifi_proofs::gen3::dev::{Dev, Flow};
use iwlwifi_proofs::gen3::plan::CMD_TFDS;
use iwlwifi_proofs::gen3::{rx_data, rx_frame};
use iwlwifi_proofs::mem::Mem;
use iwlwifi_proofs::regs::Mmio;
use libfuzzer_sys::fuzz_target;

#[path = "iwlwifi_rx_fill.rs"]
mod fill;
#[path = "iwlwifi_rx_frame_model.rs"]
mod frame_model;
#[path = "iwlwifi_rx_model.rs"]
mod model;
#[path = "iwlwifi_rx_packet_model.rs"]
mod packet_model;

use fill::Bytes;
use model::{Model, Seen};

/// Drains an input may run.
const ROUNDS: usize = 8;

/// The registers: the drain only writes the index of the free ring to them.
struct Doorbells;

impl Mmio for Doorbells {
    fn read32(&self, _: usize) -> u32 {
        0
    }
    fn write32(&self, _: usize, _: u32) {}
}

fuzz_target!(|data: &[u8]| {
    let mut b = Bytes::new(data);
    let head = b.byte();
    let csr = [CsrLayout::V1, CsrLayout::V2, CsrLayout::Gen2][usize::from(head % 3)];
    let stop_after = usize::from(head >> 3);
    let (ctrl, rbs) = (Mem::new(CMD_TFDS, 0x1000_0000), Mem::new(csr.rb_region(), 0x2000_0000));
    let mut dev = Dev::new(&Doorbells, ctrl.as_ref(), rbs.as_ref()).with_csr(csr);
    assert!(dev.rxq.init(ctrl.as_ref(), rbs.as_ref()), "the receive queue is set up");
    let mut model = Model::new(csr);
    for _ in 0..ROUNDS {
        if b.spent() {
            break;
        }
        fill::round(&mut b, &ctrl, &rbs, &mut model);
        let mut before = rbs.bytes.borrow().clone();
        let mut seen = Vec::new();
        let flow = dev.drain(&mut |p| {
            if p.cmd == REPLY_RX_MPDU_CMD && p.group <= 1 {
                let (data, frame) = (rx_data::parse(p.payload), rx_frame::parse(p.payload));
                assert_eq!(data, frame_model::data(p.payload), "the join's reading of a frame");
                assert_eq!(frame, frame_model::frame(p.payload), "the scan's reading of a frame");
            }
            seen.push(Seen::of(p.cmd, p.group, p.sequence, p.payload));
            if seen.len() == stop_after {
                Flow::Done
            } else {
                Flow::Continue
            }
        });
        let want = model.drain(&ctrl, &mut before, stop_after);
        assert_eq!(seen, want.packets, "the packets handed on are not the buffers' own");
        assert_eq!(flow == Flow::Done, want.done, "the drain stopped other than when told");
        assert_eq!(dev.bad_ids, model.bad, "a bad buffer id went uncounted");
        assert!(*rbs.bytes.borrow() == before, "a buffer went back to the device unwiped");
    }
});
