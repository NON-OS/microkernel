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

//! The serial line Settings says when the auto-lock time takes, so a boot
//! check that turned auto-lock off knows it took before it leans on it. No
//! crate paths here, so the host proofs mount this file as it is.

/// The words before and after the minutes of the line for an auto-lock time
/// of `minutes`, and the minutes when there are any: `auto-lock never` for
/// 0, which the input router reads as never, else `auto-lock after N min`.
pub fn auto_lock_said(minutes: u8) -> (&'static [u8], Option<u8>, &'static [u8]) {
    if minutes == 0 {
        (b"auto-lock never", None, b"")
    } else {
        (b"auto-lock after ", Some(minutes), b" min")
    }
}
