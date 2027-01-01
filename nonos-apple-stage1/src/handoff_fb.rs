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

//! The panel iBoot left, as the framebuffer of the handoff for the kernel
//! console: 8 bits a channel at depth 32 (BGRX), 10 bits a channel at
//! depth 30 (XRGB2101010), as m1n1 reads the video arguments of iBoot; none for
//! another depth, no base, or sizes past the fields of the handoff. Pure.

use crate::boot_args::Video;
use crate::handoff::{pixel_format, FramebufferInfo};

/// The panel as a framebuffer of 32-bit pixels the console of the kernel draws:
/// 8 bits a channel at depth 32, 10 bits a channel at depth 30, as m1n1
/// reads those of iBoot; none for another depth.
pub fn framebuffer(v: &Video, drawn_rows: u64) -> Option<FramebufferInfo> {
    let format = match v.depth & 0xff {
        32 => pixel_format::BGRX,
        30 => pixel_format::XRGB2101010,
        _ => return None,
    };
    // The kernel refuses the whole handoff for a panel of no pixels or with
    // rows shorter than its width; without one it boots, with nothing drawn.
    if v.base == 0 || v.width == 0 || v.height == 0 || v.width.checked_mul(4)? > v.stride {
        return None;
    }
    Some(FramebufferInfo {
        ptr: v.base,
        size: v.stride.checked_mul(v.height)?,
        width: u32::try_from(v.width).ok()?,
        height: u32::try_from(v.height).ok()?,
        stride: u32::try_from(v.stride).ok()?,
        pixel_format: format,
        cursor_y: u32::try_from(drawn_rows.min(v.height)).ok()?,
        phys_mm: 0,
    })
}
