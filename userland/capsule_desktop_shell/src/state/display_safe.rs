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

//! The notice that a display is on a safe mode: its driver could not read
//! the monitor's own details (its EDID) and lit it at a mode every monitor
//! takes. The compositor keeps which outputs say so, a bit each
//! (OUTPUT_SAFE); the notice is said for an output newly among them, once,
//! at start too. Pure. Held in desktop_proofs.

/// What the toast says; within a toast's 48 bytes.
pub const NOTICE: &[u8] = b"Display details can't be read; using a safe mode";

/// Whether `now` names an output on a safe mode that `was` did not.
pub fn says_safe(was: Option<u32>, now: u32) -> bool {
    now & !was.unwrap_or(0) != 0
}
