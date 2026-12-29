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
//! A controller past the primary that failed at start is tried again on a
//! growing rest and joins the multiplexer once it comes up, the slots and
//! port numbers handed out before kept; a failed controller is brought back
//! a few times in a row, and again once a rest has passed since.

use super::bench::Bench;
use super::hc_device::lock;
use crate::conformance::model::CAP_LEN;
use crate::constants::{USBSTS, USBSTS_HSE};
use crate::protocol::{E_NODEV, OP_ENABLE_SLOT, OP_GET_DEVICE_DESCRIPTOR, OP_PORT_STATUS};
use crate::setup::revive_budget::MAX_REVIVALS;
use crate::setup::waiting::{
    rest_after, rest_ms, try_due, Waiting, LONGEST_REST_MS, REST_PER_ATTEMPT,
};
use nonos_libc::Deadline;

const HIGH_SPEED: u32 = 3;
const MAIN: &str = include_str!("../../../capsule_driver_xhci/src/main.rs");
const RUNNER: &str = include_str!("../../../capsule_driver_xhci/src/server/runner.rs");

fn due(dev: u32, tries: u32) -> Waiting<u32> {
    Waiting { dev, tries, due: Deadline::after_ms(0) }
}

#[test]
fn the_rest_grows_to_a_minute_and_stays_there() {
    assert_eq!(rest_ms(0), 1_000);
    assert_eq!(rest_ms(1), 2_000);
    assert!((0..6).all(|t| rest_ms(t) < rest_ms(t + 1)));
    assert_eq!(rest_ms(6), LONGEST_REST_MS);
    assert_eq!(rest_ms(u32::MAX), LONGEST_REST_MS);
}

#[test]
fn a_controller_whose_rest_is_over_is_tried_and_kept_until_it_comes_up() {
    let mut waiting = vec![due(1, 1), due(2, 3)];
    waiting.push(Waiting::after_start(3));
    let mut tried = Vec::new();
    let pass = |waiting: &mut Vec<Waiting<u32>>, tried: &mut Vec<u32>| {
        try_due(
            waiting,
            || 0,
            |&d| {
                tried.push(d);
                if d == 2 {
                    Ok(d * 10)
                } else {
                    Err(())
                }
            },
        )
    };
    assert!(pass(&mut waiting, &mut tried).is_empty());
    assert_eq!(tried, [1], "one attempt a pass");
    assert_eq!(pass(&mut waiting, &mut tried), [20], "the next due one, the pass after");
    assert_eq!(tried, [1, 2], "the one still resting is not tried");
    let left: Vec<(u32, u32)> = waiting.iter().map(|w| (w.dev, w.tries)).collect();
    assert_eq!(left, [(3, 1), (1, 2)], "a failed one counts the try and rests behind");
    assert!(!waiting[1].due.expired(), "and rests before the next");
    let again = try_due(&mut waiting, || 0, |_| Ok::<u32, ()>(0));
    assert!(again.is_empty(), "none is tried twice in one rest");
}

/// Two controllers due at once, each of whose attempt hangs: a pass holds the
/// loop for one attempt, never the two in a row.
#[test]
fn a_pass_holds_the_loop_for_one_attempt_at_most() {
    let clock = std::cell::Cell::new(0u64);
    let mut waiting = vec![due(1, 1), due(2, 1)];
    let hung = |_: &u32| {
        clock.set(clock.get() + 3_000);
        Err::<u32, ()>(())
    };
    assert!(try_due(&mut waiting, || clock.get(), hung).is_empty());
    assert_eq!(clock.get(), 3_000, "one attempt held the pass");
    assert_eq!(waiting.iter().map(|w| w.dev).collect::<Vec<_>>(), [2, 1], "the other is next");
    assert!(try_due(&mut waiting, || clock.get(), hung).is_empty());
    assert_eq!(clock.get(), 6_000);
}

/// The primary's keyboard waits while an attempt runs, so an attempt that
/// hung for seconds is not made again each minute.
#[test]
fn an_attempt_that_took_long_is_followed_by_a_rest_in_proportion() {
    assert_eq!(rest_after(3, 0), rest_ms(3));
    assert_eq!(rest_after(6, 100), LONGEST_REST_MS);
    assert_eq!(rest_after(1, 3_000), 3_000 * REST_PER_ATTEMPT);
    assert_eq!(rest_after(1, u64::MAX), u64::MAX);
    let clock = std::cell::Cell::new(0u64);
    let mut waiting = vec![due(1, 1)];
    let hung = |_: &u32| {
        clock.set(clock.get() + 3_000);
        Err::<u32, ()>(())
    };
    assert!(try_due(&mut waiting, || clock.get(), hung).is_empty());
    let left = waiting[0].due.left_ms();
    assert!(left > u128::from(10 * LONGEST_REST_MS), "it rests well past a minute, not {left} ms");
}

#[test]
fn a_controller_that_joins_late_keeps_the_slots_and_ports_handed_out() {
    let mut b = Bench::new(HIGH_SPEED);
    b.found_two();
    let slot = b.root_device();
    let ports = b.call(OP_PORT_STATUS, &[]);
    let before = ports.body[0];
    let _second = b.join_second();
    let ports = b.call(OP_PORT_STATUS, &[]);
    assert!(ports.body[0] > before, "the second's ports are listed after the first's");
    assert_eq!(ports.body[4], 1, "the first's ports keep their numbers");
    assert_eq!(b.call(OP_GET_DEVICE_DESCRIPTOR, &[slot]).status, 0, "the slot still answers");
}

#[test]
fn the_start_puts_a_failed_controller_in_wait_and_the_sweep_tries_it() {
    let failed = MAIN.find("Err(_) => waiting.push(setup::waiting::Waiting::after_start(*dev)),");
    assert!(failed.is_some(), "a failed controller waits");
    assert!(MAIN.contains("server::run(drivers, waiting);"));
    let sweep = RUNNER.find("mux.sweep();").unwrap();
    let tried =
        RUNNER.find("try_due(&mut waiting, uptime_ms, |dev| crate::setup::run(*dev))").unwrap();
    assert!(sweep < tried && RUNNER[tried..].contains("mux.join(Context::new(d));"));
    assert!(
        RUNNER.contains("Mux::with_found(drivers.into_iter().map(Context::new).collect(), found)")
    );
}

#[test]
fn a_failed_controller_is_brought_back_again_once_it_has_rested() {
    let mut b = Bench::new(HIGH_SPEED);
    let _slot = b.root_device();
    lock(&b.hc).fault = true;
    let sts = CAP_LEN + USBSTS as usize;
    while b.bar.wrote32(sts) & USBSTS_HSE == 0 {
        std::thread::yield_now();
    }
    for _ in 0..=MAX_REVIVALS {
        assert_eq!(b.call(OP_ENABLE_SLOT, &[]).status, E_NODEV);
    }
    assert_eq!(b.mux.ctxs[0].driver.revivals, MAX_REVIVALS, "a few in a row");
    let resting = b.mux.ctxs[0].driver.revive_rest.as_ref().is_some_and(|d| !d.expired());
    assert!(resting, "the rest runs from the last revival tried");
    assert_eq!(b.call(OP_ENABLE_SLOT, &[]).status, E_NODEV);
    assert_eq!(b.mux.ctxs[0].driver.revivals, MAX_REVIVALS, "none while it rests");
    b.mux.ctxs[0].driver.revive_rest = Some(Deadline::after_ms(0));
    assert_eq!(b.call(OP_ENABLE_SLOT, &[]).status, E_NODEV);
    assert_eq!(b.mux.ctxs[0].driver.revivals, 1, "tried again once the rest passed");
}
