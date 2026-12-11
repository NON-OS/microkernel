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
//! The bytes the picture spans of a plane in the aperture. Pure, and proven on
//! the host (intel_display_proofs plane_window_tests).
//!
//! The plane of the firmware is copied row by row, `width * 4` bytes from each
//! `stride`, and its window was mapped `stride * rows` long: a plane left
//! with a stride shorter than its rows read past the window (NKA-2026-110).
//! A plane is now taken only with a stride that holds a row, and its window
//! is what the last row ends at.

/// The page-rounded length of the window that holds every row of a plane
/// `width` pixels wide, `rows` high and `stride` bytes apart, or None for a
/// plane no copy can read: no pixels, or a stride shorter than a row.
pub fn plane_window(width: u32, rows: u32, stride: u32) -> Option<u64> {
    let row = u64::from(width).checked_mul(4)?;
    if width == 0 || rows == 0 || u64::from(stride) < row {
        return None;
    }
    let last = u64::from(rows - 1).checked_mul(u64::from(stride))?;
    last.checked_add(row)?.checked_next_multiple_of(4096)
}
