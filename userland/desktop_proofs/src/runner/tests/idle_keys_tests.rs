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

//! Keys that come to an app waiting with no window are said at the first,
//! the eighth and the sixty-fourth, and at no other: a few lines a boot.
//! The line names how many came and the pid, never a key or a time.

use crate::runner::idle_keys::said_at;

#[test]
fn keys_with_no_window_are_said_a_few_times_at_most() {
    let said: Vec<u32> = (0..=100_000).filter(|&n| said_at(n)).collect();
    assert_eq!(said, [1, 8, 64]);
}

#[test]
fn the_line_names_a_count_and_the_pid_and_nothing_of_the_key() {
    let idle = include_str!("../../../../app_skeleton/src/runner/idle.rs");
    let at = idle.find("fn key_taken").expect("the key line");
    let body = &idle[at..];
    assert!(body.contains("InputKind::KeyDown"), "keys alone, not the pointer");
    assert!(body.contains("mk_getpid"), "the pid the window manager names");
    for field in ["event.code", "timestamp", "mk_time", "event.flags"] {
        assert!(!body.contains(field), "{field} is never said");
    }
    let wait = idle.find("pub(super) fn wait").expect("the wait");
    assert!(idle[wait..at].contains("key_taken("), "the wait says it");
}
