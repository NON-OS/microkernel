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
//! The summary of the benchmark counts finished projects per hour of the run
//! wall time, the time of every project included.

use agent_forge::bench::{summary, Entry};

fn entry(name: &str, shipped: bool, wall_s: u64) -> Entry {
    Entry {
        name: name.into(),
        tier: 1,
        shipped,
        passed: 2,
        sealed: 2,
        tasks: 1,
        merged: 1,
        planned: true,
        tokens: 1000,
        wall_s,
        error: None,
    }
}

#[test]
fn finished_per_hour_counts_every_project_s_time() {
    let runs = [entry("01-a", true, 1200), entry("02-b", false, 1800), entry("03-c", true, 600)];
    let (v, text) = summary(&runs, "tide 8g");
    assert_eq!(v["wall_s"], 3600);
    assert_eq!(v["finished_per_hour"], 2.0);
    assert!(text.contains("2 finished in 3600 s of wall time, 2.00 per hour"), "{text}");
}

#[test]
fn a_run_with_no_time_has_no_rate() {
    let (v, text) = summary(&[entry("01-a", true, 0)], "tide 4g");
    assert!(v["finished_per_hour"].is_null());
    assert!(text.contains("no wall time recorded"), "{text}");
}
