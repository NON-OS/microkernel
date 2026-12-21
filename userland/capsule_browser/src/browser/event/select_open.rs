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

//! A select's list in the window: opened by a click on the select (or its
//! label), worked with the pointer and the keyboard, and closed by a
//! choice, Esc, Tab, a click elsewhere or a scroll.

use nonos_toolkit::widgets::Rect;

use crate::browser::layout::boxmodel::device_px;
use crate::browser::omnibox::Change;
use crate::browser::state::State;
use crate::browser::ui::select_menu::{open_at, place};

use super::field_value::choose_option;
use super::select_list::SelectList;

#[path = "select_input.rs"]
mod input;
pub(super) use input::{select_click, select_hover, select_key, select_let_go};

/* Open the list of select `id`, the option it shows highlighted. False
 * when it has nothing to choose or is disabled, and nothing opens. */
pub(super) fn open_select(state: &mut State, id: usize) -> bool {
    let Some(mut list) = state.page_dom.as_ref().and_then(|d| SelectList::open(d, id)) else {
        return false;
    };
    if let Some(select) = select_rect(state, id) {
        open_at(&mut list, select, page_area(state));
    }
    state.ui.select = Some(list);
    state.mark(Change::Page);
    true
}

/// Close the list, if one is open, and take it off the page.
pub(super) fn close_select(state: &mut State) {
    if state.ui.select.take().is_some() {
        state.mark(Change::Page);
    }
}

/// Where the open list is drawn, in page-area coordinates; None when no
/// list is open or its select is no longer laid out.
pub fn placed(state: &State) -> Option<Rect> {
    let list = state.ui.select.as_ref()?;
    Some(place(list, select_rect(state, list.select)?, page_area(state)))
}

/* Where select `id` is on screen, in page-area coordinates, its part
 * scrolled above the page cut off. */
fn select_rect(state: &State, id: usize) -> Option<Rect> {
    let r = state.page_dom.as_ref()?.rects.get(id).filter(|r| **r != [0; 4])?.map(device_px);
    let top = r[1] - state.scroll as i32;
    let y = top.max(0);
    let (x, w, h) = (r[0].max(0), r[2].max(0), (top + r[3] - y).max(0));
    Some(Rect { x: x as u32, y: y as u32, w: w as u32, h: h as u32 })
}

fn page_area(state: &State) -> Rect {
    Rect { x: 0, y: 0, w: state.viewport_w, h: state.viewport_h }
}

/* The reader chose `option`. A select taking one choice shows it and the
 * list closes; in a `multiple` one it turns on or off and the list stays.
 * When what the select sends changed, the page hears input and change, as
 * for a checkbox (toggle_field::heard_change). */
fn choose(state: &mut State, option: usize) {
    let Some((select, multiple)) = state.ui.select.as_ref().map(|l| (l.select, l.multiple)) else {
        return;
    };
    let changed = state.page_dom.as_mut().is_some_and(|d| choose_option(d, select, option));
    match (multiple, state.ui.select.as_mut(), state.page_dom.as_ref()) {
        (true, Some(list), Some(dom)) => list.refresh(dom),
        _ => state.ui.select = None,
    }
    state.mark(Change::Page);
    if changed {
        super::toggle_field::heard_change(state, select);
    }
}
