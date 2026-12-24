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

//! The line an `http` fetch leaves on the debug log: what a booted row
//! judges a fetch by, since the body is painted on the screen only.

use super::http_log_line::{line, NOT_ANSWERED};

#[test]
fn an_answer_is_said_with_its_status_alone() {
    assert_eq!(line(Some(200)), b"[TERM-HTTP] fetch answered with status 200\n");
    assert_eq!(line(Some(404)), b"[TERM-HTTP] fetch answered with status 404\n");
    assert_eq!(line(Some(0)), b"[TERM-HTTP] fetch answered with status 0\n");
    assert_eq!(line(Some(u16::MAX)), b"[TERM-HTTP] fetch answered with status 65535\n");
    assert_eq!(line(None), NOT_ANSWERED);
}

const STEP: &str =
    include_str!("../../../capsule_terminal/src/command/builtin/nox/http/job_step.rs");

/*
 * A fetch left nothing on the debug log, so a booted row could not tell a
 * page that came from one that never did. Both ends now say so, and the
 * line is built from the status alone.
 */
#[test]
fn both_ends_of_a_fetch_are_said_and_nothing_of_where_it_went() {
    assert!(STEP.contains("say(Some(response.status));\n                emit(out, &response);"));
    assert!(STEP.contains("JobProgress {\n    say(None);"));
    assert_eq!(STEP.matches("debug_line(").count(), 1);
    assert!(STEP.contains("debug_line(line(status).as_ref())"));
}
