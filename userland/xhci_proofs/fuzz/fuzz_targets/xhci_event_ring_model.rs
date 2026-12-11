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

//! The driver every input runs, and the log of what the controller wrote,
//! which every check reads.

use xhci_proofs::constants::COMMAND_RING_TRBS;
use xhci_proofs::controller::BulkPipes;
use xhci_proofs::dma::DmaRegion;
use xhci_proofs::event_ring::fixture::{Fixture, INT_DCI, SLOT, TRB};
use xhci_proofs::event_ring::fixture_slots::interrupt_slot;
use xhci_proofs::rings::command::CommandRing;
use xhci_proofs::rings::transfer::TransferRing;
use xhci_proofs::slots::{SlotResources, SlotTable};
use xhci_proofs::trb::Trb;

pub use super::check::Bytes;
use super::events::{hostile, Aim};

/// The two slots with an interrupt endpoint on the same DCI, each the
/// endpoint of its own client.
pub const SLOTS: [u8; 2] = [SLOT, SLOT + 1];
/// Usable TRBs on a command or transfer ring; the last holds the link.
pub const RING_TRBS: u64 = COMMAND_RING_TRBS as u64 - 1;

pub struct World {
    pub fx: Fixture,
    pub cmd: CommandRing,
    pub cmd_issued: u64,
    pub(super) flush: CommandRing,
    pub(super) flush_issued: u64,
    pub ep0: TransferRing,
    pub desc: DmaRegion,
    pub hid: [SlotResources; 2],
    /// How many events had been read when the TRB of each slot was armed.
    pub armed_at: [usize; 2],
    pub pipes: BulkPipes,
    pub table: SlotTable,
    /// Every event the controller wrote, in ring order.
    pub posted: Vec<Trb>,
}

impl World {
    pub fn new() -> Self {
        let fx = Fixture::new();
        let hid = SLOTS.map(|s| interrupt_slot(&fx, s, &[INT_DCI]));
        let (cmd, flush, ep0) = (fx.command_ring(), fx.command_ring(), fx.transfer_ring());
        let desc = fx.pool.alloc(64).expect("descriptor buffer");
        let (pipes, table) = (fx.bulk_pipes(), SlotTable::new());
        let (cmd_issued, flush_issued, armed_at, posted) = (0, 0, [0; 2], Vec::new());
        Self {
            fx,
            cmd,
            cmd_issued,
            flush,
            flush_issued,
            ep0,
            desc,
            hid,
            armed_at,
            pipes,
            table,
            posted,
        }
    }

    /// Events the driver has read so far.
    pub fn taken(&self) -> usize {
        self.fx.ring.drained_total() as usize
    }

    pub fn post(&mut self, event: Trb) {
        self.fx.hc.post(event);
        self.posted.push(event);
    }

    /// Up to four events from the input, aimed by `aim`.
    pub fn noise(&mut self, b: &mut Bytes, aim: &Aim) {
        for _ in 0..b.byte() % 5 {
            let event = hostile(b, aim);
            self.post(event);
        }
    }

    /// The TRB slot `k` interrupt endpoint has armed, or will arm next.
    pub fn report_trb(&self, k: usize) -> u64 {
        let ep = &self.hid[k].interrupt[0];
        ep.armed.unwrap_or(ep.ring.enqueue_phys())
    }

    /// Aim at `issued` on `dci` of slot `SLOTS[0]`, with slot 1 report
    /// TRB as those of the other owner.
    pub fn aim_on(&self, issued: u64, dci: u8, request: u32) -> Aim {
        Aim { issued, dci, request, other: self.report_trb(1) }
    }

    /// Aim at slot `k` report TRB, the other slot as those of the other owner.
    pub fn aim(&self, k: usize, request: u32) -> Aim {
        Aim { issued: self.report_trb(k), dci: INT_DCI, request, other: self.report_trb(1 - k) }
    }

    /// Where the next command on `ring` goes, `issued` already sent there.
    pub fn next_command(ring: &CommandRing, issued: u64) -> u64 {
        (ring.crcr_value() & !0x3F) + (issued % RING_TRBS) * TRB
    }
}
