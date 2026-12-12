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
//! wall time, the time of every project included, and what Tide spent.

use agent_forge::bench::{summary, Entry};
use agent_forge::engine::Spent;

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
        spent: Spent { waves: 10, drafted: 4, input: 100, held: 60, ..Spent::default() },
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

#[test]
fn what_tide_spent_is_kept_with_each_project_and_summed_over_the_run() {
    let one = entry("01-a", true, 60);
    let back = Entry::from_json(&one.json()).unwrap_or_else(|| panic!("reads back"));
    assert_eq!(back.spent, one.spent);
    let (v, text) = summary(&[one.clone(), entry("02-b", false, 60)], "tide 16g");
    assert_eq!((v["spent"]["waves"].as_u64(), v["spent"]["held"].as_u64()), (Some(20), Some(120)));
    assert!(text.contains("tide: 20 waves kept 8 drafted tokens; memo answered 0 of 0"), "{text}");
    assert!(text.contains("120 of 200 question tokens read from the kept prompt"), "{text}");
    let mut old = one.json();
    old.as_object_mut().map(|o| o.remove("spent"));
    let old = Entry::from_json(&old).unwrap_or_else(|| panic!("a result from before reads"));
    assert_eq!(old.spent, Spent::default());
}
