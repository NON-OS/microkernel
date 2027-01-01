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

//! When the personality keeps quiet about a run.

pub(crate) mod clock;

/// A line for the log alone: the personality's own account of a run, its
/// progress, its binding and how its processes exited. A terminal's run shows
/// the person the program's output and what went wrong, nothing of this: a
/// tier run on a terminal keeps it here, and the terminal's `linux` command
/// in `note`. No line of such a run reaches the serial console either
/// (src/syscall/microkernel/debug.rs).
pub(crate) fn routine(line: &[u8]) {
    let cli = matches!(super::request::run_request(), Some((_, super::run_mode::Mode::Cli)));
    if !cli && !super::console::private() {
        super::say::note(line);
    }
}
