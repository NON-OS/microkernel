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

//! Whatever the controller writes into the event ring, run through the
//! driver consumers of it: the idle drain, the interrupt-IN polls of
//! two slots, a bulk and a control transfer, and Enable Slot. Each input is
//! a run of rounds; a round has the controller post up to four events whose
//! type, pointer, slot, endpoint, completion code and residual come from the
//! input, aimed at the TRB the consumer is about to wait on, at the other
//! those of slot, or at nothing, then runs one consumer, and may leave an event
//! half written (its cycle bit the wrong way) at the enqueue slot.
//!
//! After every round nothing has panicked, no event was read before the
//! controller wrote it (its cycle bit matched), the dequeue pointer is the
//! segment base plus the events read modulo the segment, wrapping at its
//! end, and ERDP names it with EHB and DESI right. The drain hands up
//! exactly the events written, in order, at most a batch, stopping only at
//! a transfer event, the batch limit or the last event written. A report,
//! its length or its error, comes only from the event that names its own
//! TRB, slot and endpoint (`owner`). A bulk or control length stays within
//! its request; Enable Slot answers with the slot of the completion naming
//! its command, never slot 0, and the slot table refuses one past MaxSlots.

#![no_main]

use libfuzzer_sys::fuzz_target;
use xhci_proofs::controller::drain_events;
use xhci_proofs::trb::Trb;

#[path = "xhci_event_ring_check.rs"]
mod check;
#[path = "xhci_event_ring_events.rs"]
mod events;
#[path = "xhci_event_ring_model.rs"]
mod model;
#[path = "xhci_event_ring_owner.rs"]
mod owner;
#[path = "xhci_event_ring_waits.rs"]
mod waits;

use events::{hostile, TRANSFER};
use model::{Bytes, World};

/// Rounds an input may run: enough to go round the ring several times.
const ROUNDS: usize = 96;

fuzz_target!(|data: &[u8]| {
    let mut b = Bytes::new(data);
    let mut w = World::new();
    for _ in 0..ROUNDS {
        if b.spent() {
            break;
        }
        w.make_room();
        let op = b.byte();
        match op % 6 {
            0 => drain(&mut w, &mut b),
            1 | 2 => owner::poll(&mut w, &mut b, usize::from(op % 6 - 1)),
            3 => waits::bulk(&mut w, &mut b),
            4 => waits::control(&mut w, &mut b),
            _ => waits::enable_slot(&mut w, &mut b),
        }
        if op & 0x80 != 0 {
            let half = hostile(&mut b, &w.aim(0, 8));
            w.fx.hc.scribble(half);
        }
        w.check();
    }
});

/// The idle drain: exactly the events written, in order, at most a batch.
fn drain(w: &mut World, b: &mut Bytes) {
    let aim = w.aim(0, 8);
    w.noise(b, &aim);
    let from = w.taken();
    let batch = drain_events(w.fx.intr(), &mut w.fx.ring);
    let n = batch.count;
    assert!(n <= batch.trbs.len(), "a drain of {n} past its batch");
    assert_eq!(w.taken(), from + n, "the drain read {n} and moved on by another count");
    for (got, want) in batch.trbs[..n].iter().zip(&w.posted[from..]) {
        assert!(same(got, want), "the drain handed up an event the controller never wrote");
    }
    let stops = |t: &Trb| t.get_type() == TRANSFER;
    let next = w.posted.get(from + n);
    let why = n == batch.trbs.len() || next.is_none() || next.is_some_and(stops);
    assert!(why, "the drain stopped with a written event it could take");
    assert!(!batch.trbs[..n].iter().any(stops), "the drain took a transfer event");
}

/// The same event, but for the cycle bit the controller set on its write.
fn same(a: &Trb, b: &Trb) -> bool {
    (a.d0, a.d1, a.d2, a.d3 & !1) == (b.d0, b.d1, b.d2, b.d3 & !1)
}
