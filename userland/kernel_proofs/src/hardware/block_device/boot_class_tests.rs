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

//! Which driver groups the boot disk walk passes over
//! (src/hardware/block_device/boot_class.rs): only one known to hold
//! nothing. A driver that ended any other way is never started again, so
//! its group stays undecided for the boot. A live driver is always asked.

use super::boot_class::{census_of, group_class, Census, Driver, End, GroupClass};

const CENSUS: [Census; 4] = [Census::Open, Census::Absent, Census::Present, Census::Departed];
const ENDS: [End; 7] =
    [End::Absent, End::Empty, End::GaveUp, End::Fault, End::Other(0), End::Refused, End::LeftOut];

fn drivers() -> Vec<Driver> {
    let mut all = vec![Driver::Alive, Driver::NotYet, Driver::NotBuilt];
    all.extend(ENDS.map(Driver::Ended));
    all
}

const UNDECIDED: GroupClass = GroupClass::Unknown { terminal: false };
const NEVER: GroupClass = GroupClass::Unknown { terminal: true };

#[test]
fn a_controller_not_on_the_machine_or_a_driver_not_built_is_passed_over() {
    for d in drivers().into_iter().filter(|&d| d != Driver::Alive) {
        assert_eq!(group_class(Census::Absent, d), GroupClass::Skip, "{d:?}");
    }
    for c in CENSUS {
        assert_eq!(group_class(c, Driver::NotBuilt), GroupClass::Skip, "{c:?} waits forever");
        let out = Driver::Ended(End::LeftOut);
        assert_eq!(group_class(c, out), GroupClass::Skip, "{c:?} left out by choice");
    }
}

#[test]
fn a_live_driver_is_asked_wherever_its_controller_may_be() {
    for c in CENSUS {
        assert_eq!(group_class(c, Driver::Alive), GroupClass::Ask, "{c:?}, a late controller");
    }
}

#[test]
fn only_a_driver_that_found_nothing_lets_the_walk_go_past() {
    assert_eq!(group_class(Census::Present, Driver::Ended(End::Absent)), GroupClass::Skip);
    assert_eq!(group_class(Census::Present, Driver::Ended(End::Empty)), GroupClass::Skip);
    for e in [End::GaveUp, End::Fault, End::Other(0), End::Other(1), End::Refused] {
        let d = Driver::Ended(e);
        assert_eq!(group_class(Census::Present, d), NEVER, "{e:?} passed over or waited on");
        assert_eq!(group_class(Census::Departed, d), NEVER, "{e:?}");
    }
}

#[test]
fn a_census_still_open_or_a_driver_not_started_holds_the_walk() {
    assert_eq!(group_class(Census::Present, Driver::NotYet), UNDECIDED);
    assert_eq!(group_class(Census::Departed, Driver::NotYet), UNDECIDED);
    assert_eq!(group_class(Census::Open, Driver::NotYet), UNDECIDED, "read as absent");
    for e in ENDS.into_iter().filter(|&e| e != End::LeftOut) {
        assert_eq!(group_class(Census::Open, Driver::Ended(e)), UNDECIDED, "{e:?}");
    }
}

#[test]
fn a_departed_controller_is_never_passed_over() {
    let chosen = [Driver::NotBuilt, Driver::Ended(End::LeftOut)];
    for d in drivers().into_iter().filter(|d| !chosen.contains(d)) {
        assert_ne!(group_class(Census::Departed, d), GroupClass::Skip, "{d:?}");
    }
}

#[test]
fn the_census_is_absent_only_once_closed_and_never_for_an_unknown_driver() {
    let b = [false, true];
    for (closed, now, at_close) in
        b.iter().flat_map(|&c| b.map(|n| (c, n))).flat_map(|(c, n)| b.map(|a| (c, n, a)))
    {
        assert_eq!(census_of(true, true, closed, now, at_close), Census::Departed);
        assert_eq!(census_of(false, false, closed, now, at_close), Census::Present, "unknown");
        let open = if now { Census::Present } else { Census::Open };
        let shut = if at_close { Census::Present } else { Census::Absent };
        let want = if closed { shut } else { open };
        assert_eq!(
            census_of(false, true, closed, now, at_close),
            want,
            "{closed} {now} {at_close}"
        );
    }
}
