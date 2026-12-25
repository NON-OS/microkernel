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

//! What the log is told when memory is too short to show a window. A
//! window the kernel cannot map for want of memory is not dropped, as one
//! whose app is gone is: it waits, the desktop goes on drawing everything
//! else, and it is drawn as soon as it maps. The log says so once when the
//! first window waits, and once more when none waits, not every frame.
//! Pure: compositor_proofs.

use super::AttachCache;

/// Said when a window first waits for memory.
pub const WAITING: &str =
    "Not enough memory to show every window; the rest of the desktop goes on, and a window shows once memory frees";

/// Said when every window that waited is shown.
pub const SHOWN: &str = "Memory freed; every window is shown again";

/// The line to say, given how many windows wait now and whether the log was
/// already told that some do.
pub fn note(waiting: usize, said: bool) -> Option<&'static str> {
    match (waiting > 0, said) {
        (true, false) => Some(WAITING),
        (false, true) => Some(SHOWN),
        _ => None,
    }
}

impl AttachCache {
    /// The line the last composite gives the log, if any, remembering that
    /// it was said.
    pub fn memory_note(&mut self) -> Option<&'static str> {
        let line = note(self.short, self.said_short)?;
        self.said_short = self.short > 0;
        Some(line)
    }
}
