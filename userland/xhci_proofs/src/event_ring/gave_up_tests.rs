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

//! What a bulk wait that gave up keeps for its line
//! (capsule_driver_xhci rings/event/gave_up.rs) and the line itself
//! (server/handlers/bulk/gave_up_line.rs), and the line of a request
//! answered after its caller stopped waiting (server/late_line.rs).

use super::events::{transfer, CC_SUCCESS};
use super::fixture::{Fixture, BULK_IN_DCI, SLOT};
use crate::controller::bulk_transfer;
use crate::error::XhciError;
use crate::server::handlers::bulk::gave_up_line::{line, seen_from};
use crate::server::late_line::{late, CALLER_WAIT_MS};

const TRB: u64 = 16;
const TIMEOUT: &str =
    include_str!("../../../capsule_driver_xhci/src/server/handlers/bulk/timeout.rs");
const RUNNER: &str = include_str!("../../../capsule_driver_xhci/src/server/runner.rs");
const CALL: &str = include_str!("../../../capsule_driver_usb_msc/src/xhci/call.rs");

// A transfer the controller never completes, with another TRB's event
// read on the way: the wait keeps the TRB asked for, the one the event
// named, where the ring stood and how long it waited.
#[test]
fn a_wait_that_gives_up_keeps_what_it_saw() {
    let mut fx = Fixture::new();
    let mut pipes = fx.bulk_pipes();
    let issued = pipes.in_ring.enqueue_phys();
    fx.hc.post(transfer(issued + 2 * TRB, CC_SUCCESS, 0, SLOT, BULK_IN_DCI));
    let moved = bulk_transfer(fx.db(), fx.intr(), &mut fx.ring, &mut pipes, SLOT, true, 512);
    assert_eq!(moved, Err(XhciError::TransferCompletionTimeout));
    let seen = fx.ring.take_gave_up().expect("kept");
    assert_eq!((seen.asked, seen.last_seen), (issued, Some(issued + 2 * TRB)));
    assert_eq!(seen.dequeue, 1, "past the one event read");
    assert_ne!(seen.cycle_found, seen.cycle_wanted, "nothing written at the dequeue");
    assert!((5_000..6_000).contains(&seen.waited_ms), "{}", seen.waited_ms);
    assert_eq!(fx.ring.take_gave_up(), None, "said once");
}

// A wait that completes keeps nothing.
#[test]
fn a_wait_that_completes_keeps_nothing() {
    let mut fx = Fixture::new();
    let mut pipes = fx.bulk_pipes();
    let issued = pipes.in_ring.enqueue_phys();
    fx.hc.post(transfer(issued, CC_SUCCESS, 0, SLOT, BULK_IN_DCI));
    let moved = bulk_transfer(fx.db(), fx.intr(), &mut fx.ring, &mut pipes, SLOT, true, 512);
    assert_eq!(moved, Ok(512));
    assert_eq!(fx.ring.take_gave_up(), None);
}

#[test]
fn the_line_tells_distances_and_bits_and_no_address() {
    assert_eq!(seen_from(0x1000, None), "none named");
    assert_eq!(seen_from(0x1000, Some(0x1000)), "the one asked");
    assert_eq!(seen_from(0x1000, Some(0x1000 - 3 * TRB)), "3 TRBs before it");
    assert_eq!(seen_from(0x1000, Some(0x1000 + TRB)), "1 TRBs after it");
    assert_eq!(seen_from(0x1000, Some(0x9_0000)), "off its ring");
    let seen = crate::rings::event::GaveUp {
        asked: 0xdead_b000,
        last_seen: Some(0xdead_b000 - TRB),
        dequeue: 7,
        cycle_found: 0,
        cycle_wanted: 1,
        iman: 0b10,
        erdp_lo: 0xdead_c008,
        usbsts: 1 << 3,
        waited_ms: 5_001,
    };
    let said = line(3, 4, &seen, 1, 12);
    assert_eq!(
        said,
        "[driver_xhci] bulk gave up: slot 3 endpoint 4, last TRB named 1 TRBs before it, event \
         dequeue 7 cycle 0 wanted 1, IMAN.IP 0 IMAN.IE 1 USBSTS.EINT 1 ERDP.EHB 1, endpoint state 1, \
         waited 5001 ms, recovery 12 ms\n"
    );
    assert!(!said.contains("0x") && !said.to_lowercase().contains("dead"), "no address");
    assert!(said.len() < 256, "one bounded line");
}

#[test]
fn a_request_is_said_late_only_past_its_callers_wait() {
    assert_eq!(late(0x21, CALLER_WAIT_MS), None);
    let said = late(0x21, CALLER_WAIT_MS + 1).expect("late");
    assert_eq!(said, "[driver_xhci] op 0x0021 answered 12001 ms after it came, past the 12000 ms its caller waits\n");
    assert!(
        CALL.contains(&format!("const CALL_TIMEOUT_MS: u64 = {};", "12_000")),
        "the caller's wait"
    );
    assert_eq!(CALLER_WAIT_MS, 12_000);
}

// The bulk line is said after the recovery it times, from what the wait
// kept; the late line after each request is dispatched.
#[test]
fn both_lines_are_said_where_they_are_timed() {
    let recover =
        TIMEOUT.find("recover_after(ctx, slot, dci, XhciError::TransferCompletionTimeout").unwrap();
    let said = TIMEOUT.find("take_gave_up()").unwrap();
    assert!(TIMEOUT.find("let began = uptime_ms();").unwrap() < recover && recover < said);
    assert!(TIMEOUT[said..].contains("debug_line(said.as_bytes())"));
    let dispatch = RUNNER.find("mux.dispatch(&req, body, &mut tx);").unwrap();
    assert!(RUNNER.find("let came = came(queued_ms, now);").unwrap() < dispatch);
    assert!(
        RUNNER[dispatch..].contains("late_line::late(req.op, uptime_ms().saturating_sub(came))")
    );
}
