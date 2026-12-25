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

use crate::settings::schema::blocks_for;
use crate::settings::state::State;

use super::metrics::metrics;
use super::note_wrap::page_head_h;
use super::walk_list::list_of;
use super::walk_metrics::{block_h, head_h, row_h};

#[derive(Clone, Copy)]
pub enum Item {
    Head,
    Card(usize),
    CardHead(usize),
    Row(usize, usize),
    Network(usize),
    Saved(usize),
    Wallpaper(u8),
    AppRoute(u8),
    BtDevice(usize),
    Station,
    Sent(usize),
}

/// The one place section geometry is defined. The painter and the hit test both
/// walk it, so a click can never land on pixels a different formula drew.
pub fn walk<F: FnMut(u32, u32, Item)>(state: &State, mut f: F) {
    let (m, head) = (metrics(), page_head_h(state.section, state.win_w));
    let mut y = m.pane_pad_top;
    f(y, head, Item::Head);
    y += head;
    for (bi, b) in blocks_for(state.section).iter().enumerate() {
        let bh = block_h(state, b);
        let hh = head_h(state, b);
        f(y, bh, Item::Card(bi));
        f(y, hh, Item::CardHead(bi));
        let mut ry = y + hh;
        for (ri, r) in b.rows.iter().enumerate() {
            let Some((n, item, h)) = list_of(state, r) else {
                let h = row_h(state, r);
                f(ry, h, Item::Row(bi, ri));
                ry += h;
                continue;
            };
            for i in 0..n {
                f(ry, h, item(i));
                ry += h;
            }
        }
        y += bh + m.card_gap;
    }
}
