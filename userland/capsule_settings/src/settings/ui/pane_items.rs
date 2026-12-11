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

//! The pane items the cursor never stops on: the page head, the cards and
//! their heads, and the list rows' entries (`list_rows`): Wi-Fi networks
//! and saved ones, and the devices of Bluetooth.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use crate::settings::schema::blocks_for;
use crate::settings::state::State;

use super::walk::Item;
use super::{card, list_rows, page_head};

/// `item` at `at`, in content coordinates, the full width of a card.
pub fn paint(fb: &mut PaintBuffer, state: &State, item: Item, scroll: u32, at: Rect) {
    let sy = at.y as i32 - scroll as i32;
    let blocks = blocks_for(state.section);
    match item {
        Item::Head => page_head::paint(fb, state.section, sy),
        Item::Card(bi) => card::paint(fb, state, &blocks[bi], scroll, at),
        Item::CardHead(bi) => card::paint_pill(fb, state, &blocks[bi], at.x, sy, at.w),
        Item::Network(_) | Item::Saved(_) | Item::BtDevice(_) | Item::Station | Item::Sent(_) => {
            list_rows::paint(fb, state, item, scroll, at)
        }
        Item::Row(..) | Item::Wallpaper(_) | Item::AppRoute(_) => {}
    }
}
