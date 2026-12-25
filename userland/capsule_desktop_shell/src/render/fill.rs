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

//! A rectangle filled with one colour, clipped to the surface and to the
//! rows the paint may change (toolkit paint/clip.rs).

/// `surface` is its address, stride in bytes, width and height; `rect` is x,
/// y, width and height on it.
pub fn fill_rect(
    (base_va, stride_bytes, surface_width, surface_height): (u64, u32, u32, u32),
    (rect_x, rect_y, rect_w, rect_h): (u32, u32, u32, u32),
    argb: u32,
) {
    if rect_w == 0 || rect_h == 0 || rect_x >= surface_width || rect_y >= surface_height {
        return;
    }
    let w = core::cmp::min(rect_w, surface_width - rect_x);
    let h = core::cmp::min(rect_h, surface_height - rect_y);
    let stride = stride_bytes as usize;
    let (y0, y1) = nonos_toolkit::paint::clip::cut(rect_y, rect_y + h);
    for y in y0 as usize..y1 as usize {
        let row_base = base_va as usize + y * stride + rect_x as usize * 4;
        // SAFETY: the row is clipped to the surface above: `w` words from
        // `row_base` lie inside it, and nothing else writes them while the
        // shell paints.
        let cells = unsafe { core::slice::from_raw_parts_mut(row_base as *mut u32, w as usize) };
        cells.fill(argb);
    }
}
