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
//! The line a process's end is said with, and who hears it. A clean or a
//! nonzero exit is the log's: the program has said what it had to say, and
//! a terminal's run shows only that. An end by a signal is the person's too,
//! since no program says that of itself. Pure.

use alloc::string::String;

/// Who a process's end is said to.
#[derive(Debug, PartialEq, Eq)]
pub enum Heard {
    /// The log alone, kept off a terminal's run (start_say.rs `routine`).
    Log,
    /// The person at the terminal as well as the log.
    Person,
}

/// `code` the exit's status byte, `signo` the signal that ended it, or 0.
pub fn end_line(shown: u32, code: i32, signo: i32) -> (String, Heard) {
    match signo {
        0 => (alloc::format!("[LINUX] process {shown} exited, status {code}\n"), Heard::Log),
        s => (alloc::format!("[LINUX] process {shown} ended by signal {s}\n"), Heard::Person),
    }
}
