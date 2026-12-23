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

//! The boot framebuffer zeroed by the power-off wipe, after every device has
//! stopped: on integrated graphics its memory is system DRAM, and what was
//! drawn last there is the desktop.

use super::drawing::drawable;
use super::wipe_rule::{wipe, Frame};
use crate::security::hardening::memory_sanitization::zero::secure_zero;

/// Zero the whole frame through the kernel's mapping. False when there is a
/// frame the kernel may not draw on now (its display driver holds it); true
/// when it was zeroed or there is none.
pub(crate) fn wipe_boot_frame() -> bool {
    let draw = drawable();
    let frame = match (super::state::is_mapped(), draw.as_deref()) {
        (false, _) => Frame::Absent,
        (true, None) => Frame::Held,
        (true, Some(fb)) => {
            Frame::Drawable { base: fb.base_va.as_u64(), offset: fb.offset, len: fb.frame_len() }
        }
    };
    // SAFETY: the kernel mapped [base_va + offset, + stride * height) writable
    // for its own drawing, and `draw` holds the draw count, so no driver takes
    // the scanout during the write.
    wipe(frame, |start, len| unsafe { secure_zero(start as *mut u8, len) })
}
