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
//! The display the bar is on, with its menus and tooltips:
//! output 0's part of the canvas while the displays are extended, so a
//! second display plugged in beside it takes windows and the desk but not
//! a bar stretched over both. Mirrored, or one display: the whole canvas.
//! Pure, so the proofs pin it.

pub type Rect4 = (u32, u32, u32, u32);

/// Output 0's width and height from the compositor's OUTPUT_RECTS `rects`
/// on a `canvas`: Some only when there are several outputs and the first
/// starts at the canvas's corner, holds pixels and is less than all of it.
pub fn main_of(rects: &[Rect4], canvas: (u32, u32)) -> Option<(u32, u32)> {
    let &[(0, 0, w, h), _, ..] = rects else { return None };
    let fits = w > 0 && h > 0 && w <= canvas.0 && h <= canvas.1;
    (fits && (w, h) != canvas).then_some((w, h))
}

/// The main display's size: `main` when it is known and still on the
/// `canvas`, the whole canvas otherwise.
pub fn main_size(main: Option<(u32, u32)>, canvas: (u32, u32)) -> (u32, u32) {
    match main {
        Some((w, h)) if w > 0 && h > 0 && w <= canvas.0 && h <= canvas.1 => (w, h),
        _ => canvas,
    }
}
