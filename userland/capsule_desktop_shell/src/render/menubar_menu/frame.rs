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
//! The open drop-down on screen, its shadow included: what a change of the
//! row under the pointer, and its opening, closing or going to another
//! title, repaints besides the bar.

use super::menu::{at, items};
use crate::render::layout::Rect;
use crate::state::Context;

pub fn frame(ctx: &Context) -> Option<Rect> {
    let index = ctx.menubar.open?;
    Some(at(ctx, index, &items(ctx, index, false)))
}

/// The rect the shared `Menu` is placed at holds its shadow too
/// (render/menu_view.rs), so it is the reach as well as the frame.
pub fn reach(ctx: &Context) -> Option<Rect> {
    frame(ctx)
}
