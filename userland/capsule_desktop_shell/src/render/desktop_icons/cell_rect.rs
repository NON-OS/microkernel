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

//! Screen rectangle a desktop cell occupies, for drawing and hit-testing.

use super::metrics::left;
use super::slot::slot;
use super::top::top;
use crate::state::Context;

/// The `index`th entry's cell, `cell` the grid's (grid.rs) worked out once a
/// pass, so a pass over every entry measures the names once, not once an
/// entry.
pub(super) fn cell_rect_in(
    ctx: &Context,
    (w, h): (u32, u32),
    index: usize,
) -> (u32, u32, u32, u32) {
    let (col, row) = slot(ctx, h, index);
    (left() + col * w, top() + row * h, w, h)
}
