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

//! How tall a section's pane is, for the scroll.

use super::metrics::metrics;
use super::note_wrap::page_head_h;
use super::walk_metrics::block_h;
use crate::settings::schema::blocks_for;
use crate::settings::state::State;

pub fn content_h(state: &State) -> u32 {
    let m = metrics();
    let mut h = m.pane_pad_top + page_head_h(state.section, state.win_w);
    for b in blocks_for(state.section) {
        h += block_h(state, b) + m.card_gap;
    }
    h + m.pane_pad_top
}
