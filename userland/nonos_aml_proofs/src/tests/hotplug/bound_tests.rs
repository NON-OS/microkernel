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

//! A whole check held to its time (`hotplug::bounded`): every device is
//! looked at while the clock allows, in the order given; past
//! `CHECK_LIMIT_MS` the rest are left, and the notified device is looked at
//! whatever the clock says.

use super::rig::machine;
use crate::consts::at;
use crate::hotplug::*;
use crate::probe::Probe;
use crate::run::boot;
use crate::tests::platform::run::evaluator;

/// A clock that moves `step` ms each time it is read.
fn ticking(step: u64) -> impl FnMut() -> u64 {
    let mut now = 0u64;
    move || {
        now += step;
        now
    }
}

#[test]
fn a_quick_check_looks_at_every_device_in_order() {
    let mut seen = Vec::new();
    let l = bounded(&[1, 2, 3, 4], &mut ticking(1), &mut |t| seen.push(t));
    assert_eq!(seen, [1, 2, 3, 4]);
    assert_eq!((l.looked, l.of, l.cut()), (4, 4, false));
}

#[test]
fn a_slow_check_stops_at_its_limit_and_leaves_the_rest() {
    let all: Vec<u32> = (0..256).collect();
    let mut seen = Vec::new();
    let l = bounded(&all, &mut ticking(100), &mut |t| seen.push(t));
    // The clock reads 100 ms more each look: the 20th reads 2000, the limit.
    assert_eq!(seen, (0..19).collect::<Vec<_>>());
    assert_eq!((l.looked, l.of, l.ms, l.cut()), (19, 256, CHECK_LIMIT_MS, true));
}

#[test]
fn the_notified_device_is_looked_at_whatever_the_clock_says() {
    let mut seen = Vec::new();
    let l = bounded(&[7, 8, 9], &mut ticking(CHECK_LIMIT_MS * 10), &mut |t| seen.push(t));
    assert_eq!(seen, [7]);
    assert_eq!((l.looked, l.of, l.cut()), (1, 3, true));
}

#[test]
fn a_clock_that_goes_back_does_not_stop_the_check() {
    let mut reads = [5000u64, 10, 20, 30].into_iter();
    let mut seen = Vec::new();
    let l = bounded(&[1, 2, 3], &mut || reads.next().unwrap_or(0), &mut |t| seen.push(t));
    assert_eq!((seen.len(), l.cut(), l.ms), (3, false, 0));
}

#[test]
fn nothing_to_look_at_is_no_cut() {
    let l = bounded::<u32>(&[], &mut ticking(1), &mut |_| panic!("nothing to look at"));
    assert_eq!((l.looked, l.of, l.cut()), (0, 0, false));
}

#[test]
fn a_bus_check_over_firmware_keeps_parents_before_children_when_cut() {
    let (mut aml, _) = boot(&machine(), 2);
    let rp = at(&aml, "\\_SB.PCI0.RP01").unwrap();
    let covered = targets(&aml, rp, true);
    let mut probe = Probe::default();
    let mut asked = Vec::new();
    let l = bounded(&covered, &mut ticking(CHECK_LIMIT_MS / 2), &mut |t| {
        asked.push((t, present(&mut aml, &mut evaluator(&mut probe), t)));
    });
    assert_eq!((l.looked, l.of), (1, 3), "the second look reads the limit");
    assert_eq!(asked, [(rp, Some(true))], "the root port alone, its slot left as it was");
}
