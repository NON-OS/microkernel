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

//! The menu bar by keys alone: the titles a key can move to, and the live
//! rows of an open drop-down the arrow keys step through, skipping the
//! disabled ones as the painter dims them.

use super::items::TITLE_COUNT;
use super::menu::items;
use super::title_geom::{title_w, title_x};
use crate::state::Context;
use nonos_toolkit::widgets::Menu;

/// How many titles are drawn: those that fit across the bar, at least the
/// first. A key never opens a title the bar has no room to show.
fn shown_titles(ctx: &Context) -> usize {
    let fits = (0..TITLE_COUNT).take_while(|&i| title_x(ctx, i) + title_w(ctx, i) <= ctx.main().0);
    fits.count().max(1)
}

/// The title `step` titles on from the open one, round the ends.
pub fn title_step(ctx: &Context, from: usize, step: i32) -> usize {
    let n = shown_titles(ctx) as i32;
    (from as i32 + step).rem_euclid(n) as usize
}

/// The live row `step` live rows on from `from` in title `index`'s drop-down,
/// as `Menu::next` steps; from None, 1 is the first and -1 the last.
pub fn row_step(ctx: &Context, index: usize, from: Option<usize>, step: i32) -> Option<usize> {
    Menu::next(&items(ctx, index, true), from, step)
}
