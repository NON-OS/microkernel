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

//! What the personality says, through its debug channel: `say` for what went
//! wrong and for what a guest prints, `note` for how a run is going.

use nonos_libc::slice::bytes::debug_line;

/// The kernel takes at most 256 bytes a call and drops a longer line whole.
pub(super) fn say(line: &[u8]) {
    for piece in line.chunks(256) {
        let _ = debug_line(piece.as_ref());
    }
}

/// A line about how a run is going, not about anything wrong with it. The
/// terminal `linux` command shows only the output of the program and what
/// went wrong, so these stay out of it.
pub(super) fn note(line: &[u8]) {
    if !super::terminal::started() {
        say(line);
    }
}
