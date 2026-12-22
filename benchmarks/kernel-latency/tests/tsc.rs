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
//! The counter rate a run prints: measured where there is a counter, and
//! never mistaken by the summary for a case.

use std::time::Duration;

use kernel_latency_linux::summary::parse;
use kernel_latency_linux::tsc::{hz_over, line};

#[test]
fn the_rate_is_measured_and_plausible() {
    if let Some(hz) = hz_over(Duration::from_millis(50)) {
        assert!((100_000_000..20_000_000_000).contains(&hz), "{hz}");
    }
}

#[test]
fn the_line_names_the_rate_or_its_absence() {
    assert_eq!(line(Some(3_700_000_000)), "TSC hz=3700000000");
    assert_eq!(line(None), "TSC none");
}

#[test]
fn the_summary_reads_no_case_from_it() {
    assert!(parse("TSC hz=3700000000").is_none());
}

#[test]
fn a_kernel_log_line_is_never_a_case() {
    let lines =
        kernel_latency_linux::dmesg::lines("[    0.31] foo latency bar: FAIL x\n[    0.40] ok\n");
    assert_eq!(lines[0], "LINUX dmesg [    0.31] foo latency bar: FAIL x");
    assert!(lines.iter().all(|l| parse(l).is_none()));
}
