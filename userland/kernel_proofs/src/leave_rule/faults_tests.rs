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

//! A driver that answers -19 (ENODEV), one that never answers and one that
//! dies mid-way, together: each ends inside its own budget. What it answers
//! reaches nothing: the way out's order has no input from it (power_end).
//! Suspend, switched off, has no way down to wait on. The hand-off reads the
//! ACPI tables through no lock.

use std::cell::Cell;

use super::rule::{run, Ended, Poll, CRITICAL_TOTAL_MS, TOTAL_MS};
use super::test_clock::clock;

const ENTER: &str = include_str!("../../../../src/arch/power/enter.rs");
const PREPARED: &str = include_str!("../../../../src/arch/power/prepared.rs");

/// usb_msc answers -19 at 40 ms; a stuck one never answers; one is
/// asked, then dies at 300 ms.
fn the_three(t: &Cell<u64>, i: usize) -> Poll {
    match i {
        0 if t.get() >= 40 => Poll::Answered(-19),
        2 if t.get() >= 300 => Poll::Gone,
        _ => Poll::Waiting,
    }
}

#[test]
fn an_absent_a_stuck_and_a_dying_driver_each_end_inside_its_budget() {
    for total in [TOTAL_MS, CRITICAL_TOTAL_MS] {
        let t = Cell::new(0);
        let ended = run(&[5_000, 5_000, 5_000], total, clock(&t), |i| the_three(&t, i), || {});
        assert_eq!(ended, [Ended::Answered(-19), Ended::Missed, Ended::Gone]);
        assert!(t.get() <= 5_000 + 8, "the leave phase took {} ms", t.get());
    }
}

#[test]
fn suspend_has_no_way_down_that_could_wait_on_a_driver() {
    // The one switch for S3 and suspend-to-idle is off, and the kernel takes
    // soft-off alone; when either changes, suspend needs its own bounded wait.
    let switch = include_str!("../../../../userland/capsule_acpi/src/suspend/switch.rs");
    let accepts = include_str!("../../../../src/hardware/broker/acpi/sleep_request.rs");
    assert!(switch.contains("pub const SUSPEND: bool = false;"));
    assert!(accepts.contains("state == SOFT_OFF &&"), "the kernel takes another sleep state");
}

#[test]
fn the_way_off_is_read_ahead_and_the_hand_off_takes_no_table_lock() {
    assert!(!ENTER.contains("with_data") && !ENTER.contains("parser::"), "enter takes the lock");
    let waiting =
        &PREPARED[PREPARED.find("fn prepare_waiting(").expect("prepare_waiting is gone")..];
    assert!(
        waiting.contains("prepare_shutdown(with_data)")
            && waiting.contains("with_data(|d| d.fadt)")
    );
    let trying = &PREPARED[PREPARED.find("fn prepare(").expect("prepare is gone")..];
    let trying = &trying[..trying.find("fn prepare_waiting(").unwrap_or(trying.len())];
    assert!(trying.contains("try_with_data(|d| d.fadt)"), "the panic path must never wait");
}
