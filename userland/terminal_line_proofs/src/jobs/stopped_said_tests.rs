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

//! Ctrl+C on a running program says, in plain words, that it was stopped
//! and which program it was: never a number, never `interrupted`.

use super::stopped_said::stopped_line;

fn said(cmdline: &str) -> String {
    String::from_utf8(stopped_line(cmdline.as_bytes())).expect("utf-8")
}

#[test]
fn a_stopped_program_is_named_in_plain_words() {
    assert_eq!(said("ping 10.0.0.1"), "Stopped ping.");
    assert_eq!(said("/usr/bin/python3 run.py"), "Stopped python3.", "a path by its last part");
    assert_eq!(said("  sleep 9"), "Stopped sleep.", "leading spaces are not a name");
    assert_eq!(said("make"), "Stopped make.");
    assert_eq!(said(""), "Stopped.");
    assert_eq!(said("dir/"), "Stopped.", "a trailing slash names nothing");
}

#[test]
fn no_word_of_it_is_a_number() {
    for cmd in ["ping 1.2.3.4", "sleep 30", "a/b/c 7", ""] {
        let line = said(cmd);
        let name = cmd.split(' ').find(|w| !w.is_empty()).unwrap_or("");
        let shown = line.replace(name.rsplit('/').next().unwrap_or(""), "");
        assert!(!shown.bytes().any(|b| b.is_ascii_digit()), "{line}");
    }
}

/// Both ways a job stops on Ctrl+C, an external program and the Terminal's
/// own work, say the one line, from the job's own command.
#[test]
fn every_stop_says_it_through_the_one_line() {
    let step = include_str!("../../../capsule_terminal/src/jobs/work_step.rs");
    assert!(step.contains("let said = super::super::stopped_said::stopped_line(&job.cmdline);"));
    assert_eq!(step.matches("&said").count(), 2, "the external stop and the others");
    let stop = include_str!("../../../capsule_terminal/src/jobs/external_stop.rs");
    assert!(stop.contains("out.writeln(said);"));
    for src in [step, stop] {
        assert!(!src.contains("b\"interrupted\""), "the old word is gone");
    }
    let capture = include_str!("../../../capsule_terminal/src/jobs/capture_end.rs");
    assert!(capture.contains("\"the program was stopped\""), "a redirect says it the same way");
}
