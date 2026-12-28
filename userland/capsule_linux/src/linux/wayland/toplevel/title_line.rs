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
//! xdg_toplevel.set_title: kept with its toplevel's surface, which its
//! That a program gave its window its first name, said on the log of a run
//! in its own window: the one line a test row can wait on that comes from
//! the program itself. The name is not said: it can hold a file or a person.
//! Pure, so the host proofs hold the line.

/// The line for a window named `title`; None for a name that is empty,
/// which names nothing.
pub fn line(title: &[u8]) -> Option<&'static [u8]> {
    if title.is_empty() {
        return None;
    }
    Some(b"[LINUX] the program named its window\n")
}
