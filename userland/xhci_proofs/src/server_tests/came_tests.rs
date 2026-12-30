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

//! A request queued behind a long one is answered before its caller stops
//! waiting (capsule_driver_xhci server/came.rs): its waits count from when
//! it came into the inbox, and one taken with none of that time left is
//! answered at once. Counted from when it was taken, a request that came
//! during an eleven second bulk call began with six seconds of waits of its
//! own and an abort, and its caller gave up at twelve.

use crate::controller::budget::{REPLY_MS, REQUEST_WAITS_MS};
use crate::protocol::{OP_BULK_IN, OP_CONTROLLER_STATUS, OP_HEALTHCHECK, OP_PORT_STATUS};
use crate::rings::command::ABORT_TIMEOUT_MS;
use crate::server::came::{came, too_late};
use crate::server::late_line::CALLER_WAIT_MS;

const RUNNER: &str = include_str!("../../../capsule_driver_xhci/src/server/runner.rs");
const DISPATCH: &str = include_str!("../../../capsule_driver_xhci/src/server/dispatch.rs");

#[test]
fn a_request_came_when_the_kernel_queued_it() {
    assert_eq!(came(4_000, 15_000), 4_000, "the stamp of its arrival");
    assert_eq!(came(0, 15_000), 15_000, "no stamp: when it was taken");
    assert_eq!(came(16_000, 15_000), 15_000, "a stamp later than now reads as now");
}

#[test]
fn a_request_with_no_time_left_is_answered_untouched() {
    assert!(!too_late(false, 1_000, 1_000 + REQUEST_WAITS_MS - 1), "a millisecond left");
    assert!(too_late(false, 1_000, 1_000 + REQUEST_WAITS_MS), "nothing left");
    assert!(!too_late(true, 1_000, 1_000 + 60_000), "a status request is answered");
}

/// The answer of a request that came at `came_ms` behind one served until
/// `taken_ms`, at the latest: at once when it is too late, else at the end
/// of the waits held to when it came, an abort and the reply.
fn answered_by(came_ms: u64, taken_ms: u64) -> u64 {
    let came_ms = came(came_ms, taken_ms);
    if too_late(false, came_ms, taken_ms) {
        return taken_ms;
    }
    came_ms.saturating_add(REQUEST_WAITS_MS).max(taken_ms) + ABORT_TIMEOUT_MS + REPLY_MS
}

#[test]
fn every_caller_behind_a_long_call_is_answered_in_its_own_time() {
    // The longest a request takes: its waits and one abort.
    let long = REQUEST_WAITS_MS + ABORT_TIMEOUT_MS;
    // Arrivals from 1 ms on: a stamp of 0 is no stamp.
    for arrived in [1u64, 500, 3_000, REQUEST_WAITS_MS - 1, long - 1] {
        for taken in [long, long + 10, arrived + 1, arrived + REQUEST_WAITS_MS - 1] {
            let taken = taken.max(arrived);
            let by = answered_by(arrived, taken);
            assert!(
                by.saturating_sub(arrived) < CALLER_WAIT_MS,
                "came at {arrived}, taken at {taken}, answered {} ms after it came",
                by - arrived
            );
        }
    }
}

#[test]
fn the_runner_takes_the_queued_time_and_answers_a_late_request_first() {
    let at = |s: &str| RUNNER.find(s).unwrap_or_else(|| panic!("runner.rs: {s}"));
    let recv = at("Some(&mut queued_ms)");
    let came = at("let came = came(queued_ms, now);");
    let late = at("if too_late(is_status(req.op), came, now) {");
    let refused = at("reply_with_status(&mut tx, &req, E_AGAIN);");
    let begun = at("crate::controller::budget::begin(came);");
    let dispatch = at("mux.dispatch(&req, body, &mut tx);");
    assert!(recv < came && came < late && late < refused && refused < begun && begun < dispatch);
    assert!(!RUNNER.contains("let came = uptime_ms();"), "the budget counts from the take");
    assert!(DISPATCH.contains("let status = is_status(req.op);"));
    for op in [OP_HEALTHCHECK, OP_CONTROLLER_STATUS, OP_PORT_STATUS] {
        assert!(crate::server::is_status(op), "{op:#x}");
    }
    assert!(!crate::server::is_status(OP_BULK_IN));
}
