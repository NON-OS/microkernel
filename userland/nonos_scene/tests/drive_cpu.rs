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

//! The processor load the chimney's smoke shows: busy ticks over ticks
//! passed, smoothed, never negative.

use nonos_scene::drive::{Drive, Totals};

fn at(ms: u64, busy: u64, ticks: u64) -> Totals {
    Totals { at_ms: ms, busy, ticks, ..Default::default() }
}

#[test]
fn an_idle_machine_has_no_load() {
    let mut d = Drive::new();
    d.sample(at(0, 0, 0));
    let i = d.sample(at(1000, 0, 1000));
    assert_eq!(i.cpu, 0.0);
}

#[test]
fn a_busy_machine_climbs_toward_its_load_over_seconds() {
    let mut d = Drive::new();
    d.sample(at(0, 0, 0));
    let first = d.sample(at(250, 250, 250)).cpu;
    assert!(
        first > 0.0 && first < 0.5,
        "one quarter second moves it an eighth of the way: {first}"
    );
    let mut last = first;
    for k in 2..40u64 {
        last = d.sample(at(k * 250, k * 250, k * 250)).cpu;
    }
    assert!(last > 0.95 && last <= 1.0, "ten seconds fully busy reads full: {last}");
}

#[test]
fn a_capsule_that_exits_is_not_negative_load() {
    let mut d = Drive::new();
    d.sample(at(0, 500, 1000));
    let busy = d.sample(at(1000, 1000, 2000)).cpu;
    let after = d.sample(at(2000, 200, 3000)).cpu;
    assert_eq!(after, busy, "a falling sum leaves the load where it was");
}

#[test]
fn half_busy_settles_at_half() {
    let mut d = Drive::new();
    d.sample(at(0, 0, 0));
    let mut c = 0.0;
    for k in 1..60u64 {
        c = d.sample(at(k * 250, k * 125, k * 250)).cpu;
    }
    assert!((c - 0.5).abs() < 0.01, "{c}");
}
