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

//! The sender check holds whatever the kernel's thread groups say: a group
//! of 0 is no group, so two processes the kernel puts in it are still two;
//! and pid 0 is never a sender nor an owner, even when the group table puts
//! it in the same group as the other side.

use crate::policy::admits;

/// PREPARE_SLEEP, an op for the power service alone.
const OP: u8 = 5;
const POWER: u32 = 100;

fn power_runs(name: &[u8]) -> Option<u32> {
    (name == b"power").then_some(POWER)
}

#[test]
fn a_group_of_zero_is_no_group_and_a_stranger_stays_a_stranger() {
    let zero = |_: u32| Some(0);
    assert!(admits(OP, POWER, power_runs, zero), "the owner is still itself");
    assert!(!admits(OP, POWER + 1, power_runs, zero), "group 0 shared is no group shared");
}

#[test]
fn pid_zero_is_never_a_sender_even_in_the_owners_group() {
    let joined = |p: u32| (p == 0 || p == POWER).then_some(500);
    assert!(!admits(OP, 0, power_runs, joined));
}

#[test]
fn pid_zero_is_never_an_owner_even_in_the_senders_group() {
    let zero_owns = |name: &[u8]| (name == b"power").then_some(0);
    let joined = |p: u32| (p == 0 || p == 101).then_some(500);
    assert!(!admits(OP, 101, zero_owns, joined));
}
