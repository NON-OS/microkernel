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

//! `FbGeometryReason`: why a handoff framebuffer is rejected (zero
//! dimensions, short stride, area overflow, or a framebuffer and a
//! refusal both), with a message per reason.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FbGeometryReason {
    ZeroWidth,
    ZeroHeight,
    ZeroStride,
    StrideTooSmall,
    AreaOverflow,
    /// FB_AVAILABLE and FB_REFUSED both: a framebuffer and a reason for none.
    RefusedAndAvailable,
}

impl FbGeometryReason {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::ZeroWidth => "width is zero",
            Self::ZeroHeight => "height is zero",
            Self::ZeroStride => "stride is zero",
            Self::StrideTooSmall => "stride is smaller than width * bytes_per_pixel",
            Self::AreaOverflow => "stride * height overflows or exceeds size",
            Self::RefusedAndAvailable => "the handoff claims a framebuffer and a refusal both",
        }
    }
}
