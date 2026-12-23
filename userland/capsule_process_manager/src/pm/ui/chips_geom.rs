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

use alloc::vec::Vec;

use crate::pm::state::{Filter, Screen, FILTERS};

use super::super::head_fit::head;
use super::super::metrics::metrics;
use super::super::text;

/// One chip as it is drawn: its left edge and width, the filter it names and
/// the one a press sets.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Chip {
    pub x: u32,
    pub w: u32,
    pub names: Filter,
    pub sets: Filter,
}

// The chips narrow the process list, so the row only exists on the screens that
// draw one. The head band, and through it the hit test and the painter, gate on
// this one predicate.
pub fn listed(screen: Screen) -> bool {
    matches!(screen, Screen::Overview | Screen::Processes | Screen::Authority)
}

// The single chip formula. Measured, never a glyph count: the body face is
// proportional, so the width of a label is only ever what the rasterizer says.
pub fn chip_w(filter: Filter) -> u32 {
    let m = metrics();
    text::width_of(filter.label(), m.body_px) + m.chip_pad_x * 2
}

pub fn width() -> u32 {
    let bare: u32 = FILTERS.iter().map(|f| chip_w(*f)).sum();
    bare + metrics().chip_gap * (FILTERS.len() as u32 - 1)
}

/// The width of the one chip the row folds into: the widest, so a step through
/// the filters moves nothing beside it.
pub fn fold_w() -> u32 {
    FILTERS.iter().map(|f| chip_w(*f)).max().unwrap_or(0)
}

/// The filter after `f`, round to the first again.
fn after(f: Filter) -> Filter {
    let k = FILTERS.iter().position(|g| *g == f).map_or(0, |k| k + 1);
    FILTERS[k % FILTERS.len()]
}

/// The chips as drawn, left to right from where the head band puts them, while
/// `now` is the filter in force.
pub fn row(fb_w: u32, screen: Screen, now: Filter) -> Vec<Chip> {
    let head = head(fb_w, screen);
    let Some(mut x) = head.chips else { return Vec::new() };
    if head.folded {
        return Vec::from([Chip { x, w: fold_w(), names: now, sets: after(now) }]);
    }
    let gap = metrics().chip_gap;
    let place = |f: &Filter| {
        let chip = Chip { x, w: chip_w(*f), names: *f, sets: *f };
        x += chip.w + gap;
        chip
    };
    FILTERS.iter().map(place).collect()
}

pub fn top() -> u32 {
    let m = metrics();
    m.pane_pad_top + m.head_h.saturating_sub(m.chip_h) / 2
}

// The band is asked first: it costs nothing, and the row measures the title of
// the screen, which every point of the window below the head would otherwise
// pay for.
pub fn at(fb_w: u32, screen: Screen, now: Filter, x: i32, y: i32) -> Option<Filter> {
    let (y0, m) = (top(), metrics());
    if y < y0 as i32 || y >= (y0 + m.chip_h) as i32 {
        return None;
    }
    let on = |c: &Chip| x >= c.x as i32 && x < (c.x + c.w) as i32;
    row(fb_w, screen, now).into_iter().find(on).map(|c| c.sets)
}
