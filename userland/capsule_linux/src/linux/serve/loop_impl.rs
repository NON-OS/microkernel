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

//! The service loop: take a trap from any process or thread the family
//! hosts, answer it or leave the caller parked, and end what has exited.

use nonos_libc::{mk_foreign_wait, ForeignFrame};

use super::family::Family;
use crate::linux::call::now_ms;
use crate::linux::guest::Guest;
use crate::linux::net;
use crate::linux::wayland::commit::pace;

/// How long one wait blocks before looking at the guest again.
const WAIT_MS: u64 = 250;
const CLOCK_MONOTONIC: u64 = 1;

pub fn serve(guest: Guest) -> i32 {
    let mut family = Family::new(guest);
    loop {
        let mut frame = ForeignFrame::default();
        // A sleeper, a parked wait, a closing stream, a served connection or a frame due.
        let due = [family.next_wake_ms(), net::closing_ms(), net::serve_one::wake_ms()];
        let wake = due.into_iter().chain([frames_due(&family)]).flatten().min();
        let wait = wake.map_or(WAIT_MS, |ms| ms.clamp(1, WAIT_MS));
        let woke = crate::linux::unix::waited(mk_foreign_wait(&mut frame, wait));
        /* A quiet stream waits once a pass at most (net/routed/pass.rs). */
        net::begin_pass();
        if woke > 0 && super::arch_call::served(&mut frame) {
            family.answer(&frame);
        }
        family.settle_tty_interrupt();
        family.settle_ptys();
        family.settle_sleeps();
        settle_frames(&mut family);
        family.settle_futex();
        /* The frames of the served listener, before parked calls retry (net/serve_one). */
        net::serve_one::pump();
        // After reap, so a write end that left with its process reads as end of file.
        family.reap();
        family.settle_waits();
        /* A closed stream still carries what its guest wrote (net/routed/closing.rs). */
        net::settle_closing();
        if let Some(code) = family.done() {
            super::tally::report();
            crate::linux::boxed::run_report();
            crate::linux::boxed::finish(code);
            /* What the last guest wrote and closed goes before the capsule exits. */
            net::flush_closing();
            return code;
        }
    }
}

/* Frame callbacks held for their period (wayland commit/pace.rs) go when due. */
fn settle_frames(family: &mut Family) {
    let Some(now) = now_ms(CLOCK_MONOTONIC) else { return };
    family.guests.iter_mut().for_each(|g| pace::settle(g, now));
}

fn frames_due(family: &Family) -> Option<u64> {
    let now = now_ms(CLOCK_MONOTONIC)?;
    family.guests.iter().filter_map(|g| pace::next_ms(g, now)).min()
}
