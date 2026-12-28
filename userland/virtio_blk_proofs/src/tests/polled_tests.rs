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
//! A queue with no interrupt is looked at every millisecond: a completion
//! is found the sleep after it lands, no interrupt is waited on or acked,
//! and a queue that never answers spends the budget as one with a line does.

use nonos_libc::{acks, idles, now, on_idle, waits};

use super::model::Rig;
use crate::constants::{POLL_MS, REQUEST_MS};
use crate::io::{submit, BlkError};
use crate::queue::Direction;
use crate::setup::POLLED;

#[test]
fn a_completion_is_found_the_sleep_after_it_lands() {
    let rig = Rig::modern();
    let mut q = rig.queue();
    let dev = rig.clone();
    let mut sleeps = 0;
    on_idle(move || {
        sleeps += 1;
        if sleeps == 3 {
            dev.answer(1);
        }
    });
    assert_eq!(submit(rig.transport(), &mut q, POLLED, Direction::Flush, 0, 0), Ok(()));
    assert_eq!((now(), idles()), (3, 3), "a look each millisecond");
    assert_eq!(POLL_MS, 1);
    assert_eq!((waits(), acks()), (0, 0), "no interrupt waited on or acked");
}

#[test]
fn a_queue_that_never_answers_spends_its_budget() {
    let rig = Rig::modern();
    let mut q = rig.queue();
    let r = submit(rig.transport(), &mut q, POLLED, Direction::Write, 0, 1);
    assert_eq!((r, now()), (Err(BlkError::Timeout), REQUEST_MS));
    assert_eq!(waits(), 0);
}

#[test]
fn the_modern_bring_up_acks_no_interrupt_it_does_not_hold() {
    // The host shim maps no MMIO, so the modern transport is read, not run;
    // the legacy one is run (irq_tests.rs).
    let live = include_str!("../../../capsule_driver_virtio_blk/src/setup/modern/live.rs");
    assert!(live.contains("let irq = irq::bind(&dev, epoch);"));
    assert!(live.contains("if irq.grant != irq::POLLED && mk_irq_ack(irq.grant) < 0 {"));
}
