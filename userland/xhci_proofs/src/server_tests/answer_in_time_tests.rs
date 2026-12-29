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

//! A bulk request is answered before its caller stops waiting, whatever
//! the controller does (capsule_driver_xhci controller/budget.rs): one that
//! answers nothing, no transfer, no command and no abort, costs the request
//! the waits its budget leaves and one abort, not a whole timeout for each.
//! Before the budget the bulk wait, the Reset Endpoint and the abort each
//! waited their own five seconds, fifteen in all, past the caller's twelve.

use std::time::Instant;

use super::bench::Bench;
use super::hc_device::lock;
use crate::controller::budget::{self, held, REQUEST_WAITS_MS};
use crate::protocol::{OP_BULK_IN, OP_CONFIGURE_BULK};
use crate::rings::command::ABORT_TIMEOUT_MS;
use crate::server::late_line::CALLER_WAIT_MS;

const SUPER_SPEED: u32 = 4;
const RUNNER: &str = include_str!("../../../capsule_driver_xhci/src/server/runner.rs");

fn now_ms() -> u64 {
    u64::try_from(nonos_libc::mk_uptime_ms()).unwrap_or(0)
}

#[test]
fn a_deaf_controller_still_answers_the_caller_in_time() {
    let mut b = Bench::new(SUPER_SPEED);
    let slot = b.root_device();
    let pair = [slot, 0x81, 0x02, 0, 0, 4, 0, 4];
    assert_eq!(b.call(OP_CONFIGURE_BULK, &pair).status, 0);
    lock(&b.hc).deaf = true;
    let began = Instant::now();
    budget::begin(now_ms());
    let r = b.call(OP_BULK_IN, &[slot, 0, 64, 0]);
    budget::end();
    let took = began.elapsed().as_millis() as u64;
    assert_ne!(r.status, 0, "an error, not bytes");
    assert!(took < CALLER_WAIT_MS, "answered after {took} ms");
    assert!(took >= REQUEST_WAITS_MS.min(5_000), "the bulk wait ran: {took} ms");
}

#[test]
fn every_wait_on_the_path_ends_with_the_request() {
    assert_eq!(held(5_000, 0, 123), 5_000, "no request served: the wait as asked");
    assert_eq!(held(5_000, 10_000, 8_000), 2_000, "what is left of the request");
    assert_eq!(held(5_000, 10_000, 12_000), 0, "nothing left");
    assert_eq!(held(1_000, 10_000, 2_000), 1_000, "a short wait as asked");
    const { assert!(REQUEST_WAITS_MS + ABORT_TIMEOUT_MS < CALLER_WAIT_MS, "an abort still fits") };
    let came = RUNNER.find("let came = came(queued_ms, now);").unwrap();
    let begun = RUNNER.find("crate::controller::budget::begin(came);").unwrap();
    let dispatch = RUNNER.find("mux.dispatch(&req, body, &mut tx);").unwrap();
    let ended = RUNNER.find("crate::controller::budget::end();").unwrap();
    assert!(came < begun && begun < dispatch && dispatch < ended);
    for (file, src) in [
        (
            "bulk/wait.rs",
            include_str!("../../../capsule_driver_xhci/src/controller/transfer/bulk/wait.rs"),
        ),
        (
            "wait_transfer_completion.rs",
            include_str!(
                "../../../capsule_driver_xhci/src/controller/transfer/wait_transfer_completion.rs"
            ),
        ),
        (
            "wait_command_completion.rs",
            include_str!(
                "../../../capsule_driver_xhci/src/controller/command/wait_command_completion.rs"
            ),
        ),
        (
            "settle_abort.rs",
            include_str!("../../../capsule_driver_xhci/src/controller/command/settle_abort.rs"),
        ),
    ] {
        assert!(src.contains("crate::controller::budget::after_ms("), "{file}");
        assert!(!src.contains("Deadline::after_ms("), "{file} waits its own time");
    }
}
