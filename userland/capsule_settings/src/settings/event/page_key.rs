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

//! Page Up, Page Down, Home and End on a page whose keys move no row cursor:
//! Wi-Fi and Bluetooth keep their own keys, and on a page with at most one
//! field the cursor has nowhere to move. These keys scroll the page itself, a view at a time
//! or to either end, so every row of it is reached by keyboard alone.

use nonos_app_skeleton::{EventOutcome, KEY_END, KEY_HOME, KEY_PAGE_DOWN, KEY_PAGE_UP};

use crate::settings::state::{view_h, State};
use crate::settings::ui::metrics::metrics;
use crate::settings::ui::scroll::max_scroll;

pub(super) fn page_key(state: &mut State, code: u32) -> Option<EventOutcome> {
    let view = view_h(state);
    let (limit, i) = (max_scroll(state, view), state.section.index());
    // A view less one row, so the row at the edge is seen twice, not missed.
    let step = view.saturating_sub(metrics().row_h).max(1);
    let now = state.scroll_px[i];
    state.scroll_px[i] = match code {
        KEY_PAGE_UP => now.saturating_sub(step),
        KEY_PAGE_DOWN => now.saturating_add(step).min(limit),
        KEY_HOME => 0,
        KEY_END => limit,
        _ => return None,
    };
    Some(EventOutcome::Repaint)
}
