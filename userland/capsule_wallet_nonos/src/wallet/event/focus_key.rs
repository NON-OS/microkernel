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

//! Every screen by keyboard alone. The focus moves over the controls the
//! screen on show drew, in the order it drew them: F6 on any screen, and
//! Tab, Right and Left where the screen itself does not take them (its
//! fields do). Enter presses the focused control through the same path as
//! a click on it (etna_click::pressed), the arm guard included, so the
//! keyboard reaches nothing a pointer cannot. The focus starts over when
//! the screen changes, and is drawn only once a key has moved it.

use nonos_app_skeleton::{EventOutcome, KEY_ENTER, KEY_F6, KEY_LEFT, KEY_RIGHT, KEY_TAB};

use crate::wallet::screen::focus_step::{reveal, step};
use crate::wallet::screen::hits;
use crate::wallet::state::State;

/// F6, which moves the focus on every screen, forms included.
pub(super) fn first(state: &mut State, code: u32) -> Option<EventOutcome> {
    if code == KEY_F6 {
        return Some(moved(state, false));
    }
    if code == KEY_ENTER && state.focus.view == state.view {
        if let Some(selected) = state.focus.selected.take() {
            if hits::nth(state.focus.at).is_some_and(|(press, _)| press == selected) {
                return Some(super::etna_click::pressed(state, selected));
            }
            return Some(EventOutcome::Repaint);
        }
    }
    if state.focus.selected.is_some() && state.focus.view == state.view {
        match code {
            KEY_TAB | KEY_RIGHT => return Some(moved(state, false)),
            KEY_LEFT => return Some(moved(state, true)),
            _ => state.focus.selected = None,
        }
    }
    None
}

/// Tab, Right, Left and Enter, once no screen has taken them.
pub(super) fn last(state: &mut State, code: u32) -> Option<EventOutcome> {
    match code {
        KEY_TAB | KEY_RIGHT => Some(moved(state, false)),
        KEY_LEFT => Some(moved(state, true)),
        _ => None,
    }
}

fn moved(state: &mut State, back: bool) -> EventOutcome {
    if state.focus.view != state.view {
        state.focus.view = state.view;
        state.focus.at = 0;
        state.focus.selected = None;
    }
    let count = hits::count();
    let next = if state.focus.selected.is_some() { step(count, state.focus.at, back) } else { 0 };
    state.focus.at = next;
    state.focus.selected = hits::nth(next).map(|(press, rect)| {
        if !matches!(press, hits::Press::Footer(_) | hits::Press::Back) {
            let (limit, bottom) = hits::scroll_bounds();
            let top = crate::wallet::etna::bands::bar_h().saturating_add(1);
            state.scroll = reveal(state.scroll, limit, top, bottom, rect.y, rect.h);
        }
        press
    });
    EventOutcome::Repaint
}
