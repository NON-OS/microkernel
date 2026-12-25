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

use crate::settings::schema::rows::{Block, Live, Row};
use crate::settings::state::State;

use super::field_note::note_of;
use super::metrics::metrics;
use super::note_wrap;
use super::row;
use super::walk_list::list_of;

pub fn head_h(state: &State, b: &Block) -> u32 {
    b.note.map_or(metrics().card_head_h, |n| note_wrap::head_h(n, state.win_w))
}

/// How tall row `r` stands: its band, or its wrapped lines at the card's
/// width when they are taller, at a large text size.
pub fn row_h(state: &State, r: &Row) -> u32 {
    let m = metrics();
    let band = match r {
        Row::Field(f) if note_of(*f).is_some() => m.row_note_h,
        Row::Live(_, Live::AudioOutput | Live::NymCover | Live::Clock) => m.row_note_h,
        _ => m.row_h,
    };
    band.max(row::height(state, r, card_w(state.win_w)))
}

/// How wide a card is in a window `win_w` wide: the pane, less its pad each
/// side, as the painter lays it out.
pub fn card_w(win_w: u32) -> u32 {
    let m = metrics();
    win_w.saturating_sub(m.sidebar_w + m.pane_pad_x * 2)
}

pub fn network_rows(state: &State) -> usize {
    state.wifi_network_count.max(1)
}

/// The saved networks, or one row saying there are none or why they could
/// not be read.
pub fn saved_rows(state: &State) -> usize {
    state.wifi.saved_count.max(1)
}

/// The bonded devices, or one row saying there are none or why the list
/// could not be read.
pub fn bt_rows(state: &State) -> usize {
    state.bt.bond_count.max(1)
}

/// The destinations sent to since boot, or one row saying there are none or
/// why they could not be read; and one more saying how many were dropped.
pub fn sent_rows(state: &State) -> usize {
    state.sent.count.max(1) + usize::from(state.sent.dropped > 0)
}

pub fn block_h(state: &State, b: &Block) -> u32 {
    let rows =
        b.rows.iter().map(|r| list_of(state, r).map_or(row_h(state, r), |l| l.2 * l.0 as u32));
    head_h(state, b) + rows.sum::<u32>()
}
