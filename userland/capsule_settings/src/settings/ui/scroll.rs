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

use crate::settings::schema::{blocks_for, field_count};
use crate::settings::state::State;

use super::metrics::metrics;
use super::walk::{walk, Item};
use super::walk_height::content_h;

pub fn max_scroll(state: &State, view_h: u32) -> u32 {
    content_h(state).saturating_sub(view_h)
}

/// Scroll far enough that the row of the keyboard cursor is fully inside the pane,
/// and no further. Keyboard and pointer share the scroll of the pane offset, so a
/// separate row-index scroll would fight the wheel. On the first stop the pane
/// shows its top, and on the last as much of its end as keeps that stop in
/// view: rows the cursor never stops on, such as the Power card under the last
/// field of General, are shown with it where the pane holds both, and Page
/// Down on the last stop brings the rest (`page_past_end`).
pub fn ensure_visible(state: &State, scroll: u32, view_h: u32) -> u32 {
    let n = field_count(state.section);
    match state.cursor[state.section.index()] {
        c if n > 0 && c + 1 == n => show_cursor(state, max_scroll(state, view_h), view_h),
        _ => show_cursor(state, scroll, view_h),
    }
}

/// Page Down on the last stop: the end of the page, the rows under the last
/// stop that the pane could not hold with it.
pub fn page_past_end(state: &State, view_h: u32) -> u32 {
    max_scroll(state, view_h)
}

/// Scroll far enough that the row of the keyboard cursor is fully inside the
/// pane, and no further, the first stop showing the pane's top. The end of a
/// page can be taller than the pane, and showing it whole would scroll the
/// row the cursor came to off the top.
fn show_cursor(state: &State, scroll: u32, view_h: u32) -> u32 {
    if state.cursor[state.section.index()] == 0 {
        return 0;
    }
    let Some((y, h)) = cursor_rect(state) else { return scroll.min(max_scroll(state, view_h)) };
    show_rect(state, scroll, view_h, y, h)
}

/// Scroll far enough that the rows `y` to `y + h` are fully inside the
/// pane, and no further.
pub fn show_rect(state: &State, scroll: u32, view_h: u32, y: u32, h: u32) -> u32 {
    let (mut next, pad) = (scroll, metrics().pane_pad_top);
    if y < next + pad {
        next = y.saturating_sub(pad);
    }
    let bottom = y + h;
    if bottom > next + view_h {
        next = bottom - view_h;
    }
    next.min(max_scroll(state, view_h))
}

/// Where the row under the cursor lies in the pane, if it is shown.
pub fn cursor_rect(state: &State) -> Option<(u32, u32)> {
    let blocks = blocks_for(state.section);
    let cursor = state.cursor[state.section.index()];
    let mut index = 0usize;
    let mut found = None;
    walk(state, |y, h, item| {
        let stop = match item {
            Item::Row(bi, ri) => blocks[bi].rows[ri].is_stop(),
            Item::Wallpaper(_) | Item::AppRoute(_) => true,
            _ => false,
        };
        if !stop {
            return;
        }
        if index == cursor {
            found = Some((y, h));
        }
        index += 1;
    });
    found
}
