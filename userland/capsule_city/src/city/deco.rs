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

//! The clock decoration is drawn at: smoke, steam, a figure climbing its
//! scaffold. It is not the records' clock. It moves a fixed step for each
//! frame painted while motion is on, and stands still while it is off, so
//! nothing decorative moves with the records or says when they arrived.

/// How far one painted frame moves the decorative clock, in its own ms.
pub const STEP_MS: u64 = 16;

/// Whether the decoration moves: Motion is on and Z does not hold it still.
pub fn moving(still: bool) -> bool {
    nonos_toolkit::animation::enabled() && !still
}

/// The decorative clock after one more painted frame.
pub fn advance(deco: u64, motion: bool) -> u64 {
    if motion {
        deco.wrapping_add(STEP_MS)
    } else {
        deco
    }
}
