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

//! How many unmaps of a program the serial console says: the first few, as
//! a program starts and its loads come and go, then a count when it ends.
//! A run of PHP cases unmapped about 250 times a case, and each line was
//! written to the serial port with interrupts off: 38 MB of a test share
//! were these lines alone. Pure, so kernel_proofs holds it.

/// The unmaps of a program said, each a line of its own.
pub(crate) const SAID_PER_PROGRAM: u32 = 8;

/// Whether the unmap a program makes after `before` others is said.
pub(crate) fn said(before: u32) -> bool {
    before < SAID_PER_PROGRAM
}

/// The unmaps of a program of `unmaps` in all that no line said.
pub(crate) fn unsaid(unmaps: u32) -> u32 {
    unmaps.saturating_sub(SAID_PER_PROGRAM)
}
