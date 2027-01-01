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
//! A terminal's run shows a program's own output and what the person must
//! be told: a process's exit, the binding, the calls before an end and the
//! start line go to the log alone, and an end by a signal to the person.

#[path = "../../../../capsule_linux/src/linux/serve/family_end_line.rs"]
mod family_end_line;

use family_end_line::{end_line, Heard};

const REAP_END: &str = include_str!("../../../../capsule_linux/src/linux/serve/family_reap_end.rs");
const BIND: &str = include_str!("../../../../capsule_linux/src/linux/app/bind.rs");
const RECENT: &str = include_str!("../../../../capsule_linux/src/linux/recent_say.rs");
const START_TIME: &str = include_str!("../../../../capsule_linux/src/linux/start_time/end.rs");

#[test]
fn an_exit_is_the_logs_and_a_signal_the_persons() {
    let clean = (String::from("[LINUX] process 2 exited, status 0\n"), Heard::Log);
    assert_eq!(end_line(2, 0, 0), clean);
    let failed = (String::from("[LINUX] process 4 exited, status 101\n"), Heard::Log);
    assert_eq!(end_line(4, 101, 0), failed);
    let killed = (String::from("[LINUX] process 3 ended by signal 11\n"), Heard::Person);
    assert_eq!(end_line(3, 0, 11), killed);
}

#[test]
fn each_is_said_where_it_is_heard() {
    let log = "(line, Heard::Log) => crate::linux::start_say::routine(line.as_bytes()),";
    let person = "(line, Heard::Person) => crate::linux::start::say(line.as_bytes()),";
    assert!(REAP_END.contains(log) && REAP_END.contains(person));
    assert!(!REAP_END.contains("exited, status"), "the end line is family_end_line.rs's");
}

#[test]
fn the_capsules_own_account_is_the_logs() {
    let routine = |src: &str, what: &str| {
        let said = format!("crate::linux::start_say::routine({what}.as_bytes());");
        assert!(src.contains(&said), "{said}");
        assert!(!src.contains("debug_line"), "{what} goes to the terminal");
    };
    routine(BIND, "line");
    routine(START_TIME, "text");
    routine(RECENT, "line");
}
