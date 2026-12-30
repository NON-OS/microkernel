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
//! The connection debounce on a host that keeps the driver off the CPU
//! (capsule_driver_xhci controller/port/debounce.rs): each 25 ms sleep
//! lasts far longer, as with four vCPUs on two busy host CPUs. The connect
//! status is judged on the clock, a sample taken after each sleep, so a
//! device connected throughout is a device, and a port that bounces or
//! ends empty is still none.

use std::cell::Cell;

use crate::constants::PORTSC_CCS;
use crate::controller::port::debounce::{settle, DEBOUNCE_STEP_MS, DEBOUNCE_TIMEOUT_MS};
use crate::error::XhciError;

/// A host whose every sleep of a step lasts `slept` ms, a port whose
/// status at the n-th read is `status(n)`; what the debounce answers.
fn on_host(slept: impl Fn(u64) -> u64, status: impl Fn(u32) -> u32) -> Result<u32, XhciError> {
    let clock = Cell::new(10_000u64);
    let reads = Cell::new(0u32);
    let naps = Cell::new(0u64);
    settle(
        || {
            let n = reads.get();
            reads.set(n + 1);
            status(n)
        },
        || clock.get(),
        |ms| {
            assert_eq!(ms, DEBOUNCE_STEP_MS);
            let k = naps.get();
            naps.set(k + 1);
            clock.set(clock.get() + slept(k));
        },
        || false,
    )
}

const CONNECTED: u32 = PORTSC_CCS | 0x200;

#[test]
fn a_device_connected_throughout_is_a_device_on_a_host_that_sleeps_long() {
    for slow in [25u64, 100, 400, 700, 2_000, 8_000] {
        let got = on_host(|_| slow, |_| CONNECTED);
        assert_eq!(got.ok(), Some(CONNECTED), "each step slept {slow} ms");
    }
}

#[test]
fn a_late_wake_is_looked_at_before_the_deadline_is_judged() {
    // A single sleep that lasts past the whole debounce time.
    let got = on_host(|k| if k == 0 { DEBOUNCE_TIMEOUT_MS + 500 } else { 25 }, |_| CONNECTED);
    assert_eq!(got.ok(), Some(CONNECTED));
}

#[test]
fn a_port_that_keeps_bouncing_is_no_device_on_any_host() {
    for slow in [25u64, 400, 2_000] {
        let got = on_host(|_| slow, |n| if n % 2 == 0 { CONNECTED } else { 0 });
        assert!(
            matches!(got, Err(XhciError::NoDeviceOnPort)),
            "each step slept {slow} ms: {got:?}"
        );
    }
}

#[test]
fn a_port_that_ends_empty_is_no_device() {
    for slow in [25u64, 700] {
        let got = on_host(|_| slow, |n| if n < 1 { CONNECTED } else { 0 });
        assert!(matches!(got, Err(XhciError::NoDeviceOnPort)), "{slow}: {got:?}");
        assert!(matches!(on_host(|_| slow, |_| 0), Err(XhciError::NoDeviceOnPort)));
    }
}

#[test]
fn on_a_quick_host_the_status_must_hold_four_steps() {
    // Connected after three reads of nothing: stable from the fourth.
    let reads = Cell::new(0u32);
    let got = on_host(
        |_| 25,
        |n| {
            reads.set(n);
            if n < 3 {
                0
            } else {
                CONNECTED
            }
        },
    );
    assert_eq!(got.ok(), Some(CONNECTED));
    assert!(reads.get() >= 3 + 4, "held 100 ms after the connect: {} reads", reads.get());
}

#[test]
fn a_failed_controller_ends_the_debounce_at_once() {
    let got = settle(|| CONNECTED, || 0, |_| panic!("slept"), || true);
    assert!(matches!(got, Err(XhciError::ControllerDead)));
}
