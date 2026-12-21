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

use nonos_app_skeleton::{
    EventOutcome, InputEvent, KEY_DOWN, KEY_END, KEY_ENTER, KEY_ESC, KEY_HOME, KEY_PAGE_DOWN,
    KEY_PAGE_UP, KEY_TAB, KEY_UP, MOD_SHIFT,
};

use crate::browser::omnibox::{route, Change, Focus, Route, ScrollAct};
use crate::browser::state::State;

use super::field_at::{field_at, Field};

/* A key while the page has the keyboard: a focused field types, scroll
 * keys scroll, Tab walks what the keyboard can reach, Enter or Space acts
 * on a reached button, box, list or link (Space scrolls past a link, as
 * elsewhere), and Esc leaves it or stops a load. */
pub fn on_page_key(state: &mut State, event: InputEvent, route: Route) -> EventOutcome {
    let shift = event.flags & MOD_SHIFT != 0;
    let route = match route {
        Route::Field(id) if !typed_into(state, id) => match event.code {
            KEY_ENTER => return super::activate::activate(state, id),
            0x20 if !is_link(state, id) => return super::activate::activate(state, id),
            _ => scroll_route(event.code),
        },
        r => r,
    };
    match (route, event.code) {
        (_, KEY_TAB) => super::tab_focus::tab_focus(state, shift),
        (Route::Field(_) | Route::Scroll | Route::Page, KEY_ESC) if state.focus.is_some() => {
            state.focus_page(None);
            state.mark(Change::Page);
            EventOutcome::Repaint
        }
        (Route::Field(id), _) => super::field_key::field_key(state, id, event),
        (Route::Scroll, code) => {
            let act = match code {
                KEY_UP => ScrollAct::Line(-1),
                KEY_DOWN => ScrollAct::Line(1),
                KEY_PAGE_UP => ScrollAct::Page(-1),
                KEY_PAGE_DOWN => ScrollAct::Page(1),
                0x20 if shift => ScrollAct::Page(-1),
                0x20 => ScrollAct::Page(1),
                KEY_HOME => ScrollAct::Home,
                KEY_END => ScrollAct::End,
                _ => return EventOutcome::Idle,
            };
            match super::scroll_by::apply_scroll(state, act) {
                true => EventOutcome::Repaint,
                false => EventOutcome::Idle,
            }
        }
        (_, KEY_ESC) if state.loading() => {
            super::stop::stop(state);
            EventOutcome::Repaint
        }
        _ => EventOutcome::Idle,
    }
}

/* The focused element is a text field, which takes the keys typed. */
fn typed_into(state: &State, id: usize) -> bool {
    let dom = state.page_dom.as_ref();
    dom.is_some_and(|d| matches!(field_at(d, id), Field::Edit(f) if f == id))
}

fn is_link(state: &State, id: usize) -> bool {
    state.page_dom.as_ref().is_some_and(|d| d.nodes.get(id).is_some_and(|n| n.tag == "a"))
}

/* Where a key goes from a reached element that types nothing: the scroll
 * keys scroll, as with nothing reached. */
fn scroll_route(code: u32) -> Route {
    route(Focus::Page, None, code)
}
