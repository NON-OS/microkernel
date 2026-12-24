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

use crate::render::fill::fill_rect;
use crate::state::Context;

/// Clear the frame being painted to transparent: the whole of it, or for a
/// band frame its band alone (render/band_frame.rs).
pub fn clear_overlay(ctx: &Context) {
    let (y, h) = match ctx.band {
        Some((start, end)) => (start, end.saturating_sub(start)),
        None => (0, ctx.height),
    };
    fill_rect(
        (ctx.backing_va, ctx.stride, ctx.width, ctx.height),
        (0, y, ctx.width, h),
        super::constants::TRANSPARENT,
    );
}
