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

//! What of the boot framebuffer the power-off wipe zeroes. Pure, so the
//! host proofs mount it: a frame that cannot be zeroed is never called wiped.

/// The boot framebuffer as the wipe finds it.
pub(crate) enum Frame {
    /// The kernel never mapped one.
    Absent,
    /// Mapped, but its display driver holds it.
    Held,
    /// The kernel may draw on it: the mapping's base, where the frame starts
    /// in it, and the length of the frame when its geometry gives one.
    Drawable { base: u64, offset: usize, len: Option<usize> },
}

/// Zero the frame through `zero(start, len)`; false when it could not be.
pub(crate) fn wipe(frame: Frame, zero: impl FnOnce(u64, usize)) -> bool {
    match frame {
        Frame::Absent => true,
        Frame::Held | Frame::Drawable { len: None, .. } => false,
        Frame::Drawable { base, offset, len: Some(len) } => {
            zero(base.saturating_add(offset as u64), len);
            true
        }
    }
}
