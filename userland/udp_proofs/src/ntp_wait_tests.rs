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
//! net.ntp asks no time server on an anonymous network, or before it has
//! one, and looks at the choice again every 30 s. Each wait is one park for
//! its whole length: a simulated minute of it wakes the capsule twice.

use nonos_libc::{mk_uptime_ms, serial, wakes};

use crate::ntp_util::sleep_ms;

/// The wait between looks at the network choice (net.ntp `run.rs`).
const ROUTE_CHECK_MS: u64 = 30_000;

#[test]
fn a_minute_between_route_checks_wakes_the_capsule_twice() {
    let _guard = serial();
    let (woke, from) = (wakes(), mk_uptime_ms());
    sleep_ms(ROUTE_CHECK_MS);
    sleep_ms(ROUTE_CHECK_MS);
    assert!(mk_uptime_ms() - from >= 60_000, "the waits ran their length");
    assert_eq!(wakes() - woke, 2, "one wakeup per wait");
}

#[test]
fn a_wait_already_over_does_not_park() {
    let _guard = serial();
    let woke = wakes();
    sleep_ms(0);
    assert_eq!(wakes(), woke);
}
