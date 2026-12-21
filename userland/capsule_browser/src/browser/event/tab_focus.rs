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

use nonos_app_skeleton::EventOutcome;

use crate::browser::layout::boxmodel::device_px;
use crate::browser::omnibox::{Change, ScrollAct};
use crate::browser::state::State;

use super::field_at::focusable;

/* Tab and Shift+Tab walk what the page lets the keyboard reach, in
 * document order and wrapping round: its text fields, buttons, boxes,
 * lists and links. The one reached is brought into view, and Enter or
 * Space acts on it (activate). */
pub(super) fn tab_focus(state: &mut State, back: bool) -> EventOutcome {
    let Some(dom) = state.page_dom.as_ref() else {
        return EventOutcome::Idle;
    };
    let stops: Vec<usize> = (1..dom.nodes.len()).filter(|&i| focusable(dom, i)).collect();
    if stops.is_empty() {
        return EventOutcome::Idle;
    }
    let n = stops.len();
    let at = state.focus.and_then(|f| stops.iter().position(|&x| x == f));
    let next = match (at, back) {
        (None, false) => 0,
        (None, true) => n - 1,
        (Some(i), false) => (i + 1) % n,
        (Some(i), true) => (i + n - 1) % n,
    };
    let id = stops[next];
    let [_, y, _, h] = dom.focus_box(id).unwrap_or([0; 4]).map(device_px);
    state.focus_page(Some(id));
    state.mark(Change::Page);
    let top = state.scroll as i32;
    if y < top || y + h > top + state.viewport_h as i32 {
        let to = y as i64 - state.viewport_h as i64 / 3;
        super::scroll_by::apply_scroll(state, ScrollAct::To(to));
    }
    EventOutcome::Repaint
}
