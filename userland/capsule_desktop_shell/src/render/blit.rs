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

//! A picture kept already scaled (state/ctx/logo_kept.rs), each pixel the
//! area mean of the source pixels under it (`blit_mean`), laid over what is
//! there.

use super::blit_over::over;

/// Lay `means`, a picture `dw` pixels wide kept already scaled (state/ctx/
/// logo_kept.rs), with its top left at (dx, dy), clipped to the surface and
/// to the rows the paint may change (toolkit paint/clip.rs).
pub fn blit_means(
    (base_va, stride_bytes, surface_width, surface_height): (u64, u32, u32, u32),
    (dx, dy): (u32, u32),
    ((dw, _), means): &crate::state::ctx::logo_kept::Scaled,
) {
    let stride = stride_bytes as usize;
    for (row, line) in means.chunks_exact((*dw).max(1) as usize).enumerate() {
        let py = dy + row as u32;
        if py >= surface_height {
            break;
        }
        if !nonos_toolkit::paint::clip::keeps(py) {
            continue;
        }
        for (col, mean) in line.iter().enumerate() {
            let px = dx + col as u32;
            if px >= surface_width {
                break;
            }
            let Some([r, g, b, a]) = *mean else { continue };
            let cell = (base_va as usize + py as usize * stride + px as usize * 4) as *mut u32;
            // SAFETY: cell is inside the surface (clipped above).
            unsafe { over(cell, r.into(), g.into(), b.into(), a.into()) };
        }
    }
}
