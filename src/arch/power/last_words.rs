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

//! What a machine that would not power off says last: one line on serial and
//! one on the panel, that it is safe to switch off by hand. Only a wipe that
//! has finished makes a `Wiped`, so nothing says so before; and the words
//! name what the wipe did not reach.

/// How much a finished wipe reached.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Wiped {
    /// Every part of the power-off wipe.
    Whole,
    /// Every part but those it named on serial.
    Partly,
    /// The panic wipe: the kernel heap and the keys, not process memory.
    HeapOnly,
}

pub(crate) const SAFE: &[u8] = b"It is safe to switch off now.";

impl Wiped {
    /// The line under `SAFE`.
    pub(crate) const fn words(self) -> &'static [u8] {
        match self {
            Wiped::Whole => b"Memory is wiped, but the machine did not power itself off.",
            Wiped::Partly => b"Memory is wiped except for the parts the serial log names.",
            Wiped::HeapOnly => b"The kernel heap is wiped; the memory of programs is not.",
        }
    }
}
