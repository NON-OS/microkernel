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

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use crate::settings::schema::blocks_for;
use crate::settings::state::State;

use super::metrics::metrics;
use super::row;
use super::walk::{walk, Item};
use super::wallpaper_row;

/// Paints the section pane into `fb`, which is the window minus the sidebar.
/// Every rectangle comes from `walk`, the same walker the hit test uses.
pub fn paint(fb: &mut PaintBuffer, state: &State, scroll: u32, view_w: u32, view_h: u32) {
    let card_x = metrics().pane_pad_x;
    let card_w = view_w.saturating_sub(card_x * 2);
    let blocks = blocks_for(state.section);
    let mut field_index = 0usize;
    walk(state, |y, h, item| {
        let sy = y as i32 - scroll as i32;
        let offscreen = sy >= view_h as i32 || sy + h as i32 <= 0;
        let at = Rect { x: card_x, y, w: card_w, h };
        if let Item::Row(bi, ri) = item {
            let r = &blocks[bi].rows[ri];
            let index = field_index;
            if r.is_stop() {
                field_index += 1;
            }
            if offscreen {
                return;
            }
            row::paint(fb, state, r, scroll, at, index);
            if ri + 1 < blocks[bi].rows.len() {
                row::hairline(fb, scroll, card_x, card_w, y, h);
            }
            return;
        }
        if let Item::Wallpaper(i) = item {
            let index = field_index;
            field_index += 1;
            if !offscreen {
                wallpaper_row::paint(fb, state, i, scroll, at, index);
                row::hairline(fb, scroll, card_x, card_w, y, h);
            }
            return;
        }
        if let Item::AppRoute(i) = item {
            let index = field_index;
            field_index += 1;
            if !offscreen {
                super::app_route_row::paint(fb, state, i, scroll, at, index);
                row::hairline(fb, scroll, card_x, card_w, y, h);
            }
            return;
        }
        if offscreen {
            return;
        }
        super::pane_items::paint(fb, state, item, scroll, at);
    });
}
