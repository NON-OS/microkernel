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

//! The one read bucket of loads that are not a launcher: it holds at most
//! `LOAD_BUDGET`, refills at `LOAD_BUDGET` a second and never on a clock that
//! goes backward, a charge that does not fit takes nothing, and without a
//! clock a load is refused before vfs is asked.

use crate::fixtures::{put_artifacts, NAME};
use crate::frame::{by_name_in, by_name_payload, frame, reply};
use crate::mounts::caps_of::hold;
use crate::mounts::clock::set_ms;
use crate::protocol::{EAGAIN, OP_LOAD_BY_NAME};
use crate::server::gate::Sender;
use crate::server::load_budget::{LoadBudget, LOAD_BUDGET};
use crate::{clients::vfs, syscall, CAPS_OF_SPAWN_WINDOW as WINDOW};

const MIB: u64 = 1024 * 1024;

#[test]
fn charges_add_up_and_one_that_does_not_fit_takes_nothing() {
    assert_eq!(LOAD_BUDGET, 32 * MIB);
    let mut budget = LoadBudget::new();
    assert!(budget.charge(7_000, 12 * MIB) && budget.charge(7_000, 12 * MIB));
    assert!(!budget.charge(7_000, 12 * MIB), "a third 12 MiB at the same instant");
    assert_eq!(budget.left(7_000), 8 * MIB, "a refused charge took nothing");
    assert!(!budget.charge(7_000, LOAD_BUDGET + 1));
}

#[test]
fn the_bucket_refills_at_the_budget_a_second_and_holds_no_more_than_the_budget() {
    let mut budget = LoadBudget::new();
    assert_eq!(budget.left(60_000), LOAD_BUDGET, "a long idle fills it to the brim, no more");
    assert!(budget.charge(60_999, LOAD_BUDGET));
    assert_eq!(budget.left(60_999), 0);
    assert_eq!(budget.left(61_000), LOAD_BUDGET / 1000, "one millisecond, a thousandth");
    assert_eq!(budget.left(61_999), LOAD_BUDGET, "a full second, a full bucket");
    assert_eq!(budget.left(120_000), LOAD_BUDGET);
}

#[test]
fn a_clock_that_goes_backward_refills_nothing() {
    let mut budget = LoadBudget::new();
    assert!(budget.charge(5_000, LOAD_BUDGET));
    assert_eq!(budget.left(4_999), 0);
    assert_eq!(budget.left(0), 0);
    assert_eq!(budget.left(5_000), 0, "back at the time of the charge, still nothing");
    assert_eq!(budget.left(5_001), LOAD_BUDGET / 1000);
}

#[test]
fn a_failing_clock_refuses_a_sender_that_is_not_a_launcher_before_vfs() {
    hold(&[(50, WINDOW)]);
    set_ms(-1);
    let f = frame(OP_LOAD_BY_NAME, &by_name_payload(0x18, &[]));
    put_artifacts(NAME, None);
    syscall::reset(0);
    let other = by_name_in(&f, Sender { pid: 77, sent_ms: 0 }, &mut LoadBudget::new());
    assert_eq!(other, reply(EAGAIN, &[]));
    assert!(vfs::lookups().is_empty(), "vfs was asked a length");
    let launcher = by_name_in(&f, Sender { pid: 50, sent_ms: 0 }, &mut LoadBudget::new());
    assert_eq!(launcher, reply(0, &0u32.to_le_bytes()), "a launcher reads no clock");
}
