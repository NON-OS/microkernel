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

//! Where the panel console stopped, for the boot log to take the screen
//! under it: the band the loader lines fill is kept, and the log goes on
//! from the next row the panel would have drawn.

use core::sync::atomic::Ordering;

use super::panel::{BASE, COL, ROW, TOP};
use super::panel_draw::CELL_H;

/// The first row under the loader lines, the next row free and the row
/// pitch, in pixels; None when the panel never drew.
pub(crate) fn rows() -> Option<(u32, u32, u32)> {
    if BASE.load(Ordering::Acquire) == 0 {
        return None;
    }
    let (row, col) = (ROW.load(Ordering::Relaxed), COL.load(Ordering::Relaxed));
    let next = if col > 0 { row.saturating_add(CELL_H) } else { row };
    Some((TOP.load(Ordering::Relaxed), next, CELL_H))
}

/// Draw no more: a stop notice now owns the foot of the panel, or userspace
/// the whole of it.
pub(crate) fn release() {
    BASE.store(0, Ordering::Release);
}
