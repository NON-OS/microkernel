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

//! The job in front says on the log that it ended, with its status and time
//! alone: never the line it was run as.

use super::front_ended::front_ended;

#[test]
fn the_line_says_the_status_and_the_time_and_ends_the_line() {
    let line = String::from_utf8(front_ended(1, 2500)).expect("utf-8");
    assert_eq!(line, "[TERM-JOB] the job in front ended with status 1 after 2500 ms\n");
    let ok = String::from_utf8(front_ended(0, 0)).expect("utf-8");
    assert!(ok.starts_with("[TERM-JOB] ") && ok.contains("status 0") && ok.ends_with('\n'));
}

#[test]
fn the_reap_leaves_the_line_for_every_job_in_front() {
    let reap = include_str!("../../../capsule_terminal/src/jobs/reap.rs");
    let at = reap.find("state.close_block(status == 0, elapsed);").expect("the foreground close");
    let after = &reap[at..];
    let said = after.find("front_ended(status, elapsed)").expect("the line follows the close");
    assert!(said < after.find("state.fg_running = false;").expect("before the prompt takes keys"));
}
