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
//! The ink of the duration beside a command block.
//! The open select list's input: a click chooses or closes, the keys move
//! and choose, the pointer lights a row, and letting go holds none
//! (select_open).

use nonos_app_skeleton::{
    EventOutcome, InputEvent, KEY_DOWN, KEY_END, KEY_ENTER, KEY_ESC, KEY_HOME, KEY_PAGE_DOWN,
    KEY_PAGE_UP, KEY_TAB, KEY_UP,
};
use nonos_toolkit::widgets::rect::contains;

use crate::browser::omnibox::Change;
use crate::browser::state::State;
use crate::browser::ui::select_menu::row_at;

use super::super::select_list::MAX_ROWS;
use super::{choose, close_select, placed};

/* A click while the list is open, on the page area: a row chooses its
 * option, one on a heading or a disabled option does nothing, and a click
 * off the list only closes it, as a click outside a dropdown does in other
 * browsers. */
pub(in crate::browser::event) fn select_click(
    state: &mut State,
    event: InputEvent,
) -> EventOutcome {
    let (x, y) = (event.x, event.y);
    let row = match (placed(state), state.ui.select.as_mut()) {
        (Some(at), Some(list)) => {
            list.pointer.pressed(x, y);
            contains(at, x, y).then(|| row_at(list, at, x, y))
        }
        _ => None,
    };
    match row {
        Some(None) => state.mark(Change::Page),
        Some(Some(i)) => {
            if let Some(list) = state.ui.select.as_mut() {
                list.hi = i;
            }
            if let Some(option) = state.ui.select.as_ref().and_then(|l| l.highlighted()) {
                choose(state, option);
            }
        }
        None => close_select(state),
    }
    EventOutcome::Repaint
}

/* A key while the list is open. Up and Down move the highlight over the
 * options that can be chosen, Page Up and Page Down a list's height, Home
 * and End to either end; Enter or Space chooses; Esc and Tab close. Every
 * other key is the list's while it is open, as in other browsers. */
pub(in crate::browser::event) fn select_key(state: &mut State, event: InputEvent) -> EventOutcome {
    let Some(list) = state.ui.select.as_mut() else { return EventOutcome::Idle };
    let page = MAX_ROWS as i32 - 1;
    match event.code {
        KEY_UP => list.step(-1),
        KEY_DOWN => list.step(1),
        KEY_PAGE_UP => list.step(-page),
        KEY_PAGE_DOWN => list.step(page),
        KEY_HOME => list.to_end(false),
        KEY_END => list.to_end(true),
        KEY_ENTER | 0x20 => {
            if let Some(option) = list.highlighted() {
                choose(state, option);
            }
            return EventOutcome::Repaint;
        }
        KEY_ESC | KEY_TAB => {
            close_select(state);
            return EventOutcome::Repaint;
        }
        _ => return EventOutcome::Idle,
    }
    state.mark(Change::Page);
    EventOutcome::Repaint
}

/* The pointer over the open list highlights the row under it. Answers
 * whether the list must be drawn again: the highlight moved, or a press is
 * held, whose row lights only while the pointer stays on it. */
pub(in crate::browser::event) fn select_hover(state: &mut State, x: i32, y: i32) -> bool {
    let at = placed(state);
    let Some(list) = state.ui.select.as_mut() else { return false };
    list.pointer.moved(x, y);
    let held = list.pointer.state(|_, _| true).pressed;
    let row = at.and_then(|at| row_at(list, at, x, y)).filter(|&i| i != list.hi);
    if let Some(i) = row {
        list.hi = i;
    }
    if row.is_some() || held {
        state.mark(Change::Page);
    }
    row.is_some() || held
}

/* The button came up, or the pointer left the page: no row is held. */
pub(in crate::browser::event) fn select_let_go(state: &mut State, left: bool) {
    let Some(list) = state.ui.select.as_mut() else { return };
    let held = list.pointer.state(|_, _| true).pressed;
    match left {
        true => list.pointer.left(),
        false => list.pointer.released(),
    }
    if held {
        state.mark(Change::Page);
    }
}
