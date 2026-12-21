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

use nonos_app_skeleton::{EventOutcome, InputEvent};

use nonos_qjs::Press;

use crate::browser::layout::boxmodel::css_px;
use crate::browser::omnibox::{focus_after, Region};
use crate::browser::state::State;

use super::click_on::{click_on, Clicked};

/* A click on the page. Script listeners see it first; only a listener that
 * calls preventDefault stops the default action, so a page that merely
 * listens for clicks (most of the web does) keeps working links and fields.
 * Then a checkbox or radio button is checked, a form field takes focus, a
 * submit control submits, a label passes the click to its control, and a
 * link is followed. The link is read before the listeners run, as the
 * default action belongs to the element that was clicked. Before the
 * click the page hears the press itself (page_input::page_press), and a
 * press on no element lands on the body. */
pub fn on_page_click(state: &mut State, event: InputEvent) -> EventOutcome {
    let y = event.y;
    let link = super::link_under::link_under(state, event.x, y);
    let scroll = state.scroll as i32;
    let hit = state.box_doc.as_ref().and_then(|b| b.hit_node(event.x, y, scroll));
    let node = hit.or_else(|| super::page_input::body(state));
    let mut field = None;
    let mut prevented = false;
    if let Some(node) = node {
        let press = super::page_input::press_at(&event, css_px(event.x), css_px(y));
        super::page_input::page_press(state, node, &press);
        let click = Press { buttons: 0, ..press };
        match click_on(state, node, true, &click) {
            Clicked::Done => {
                state.focus_page(None);
                return EventOutcome::Repaint;
            }
            Clicked::Field(id) => field = Some(id),
            Clicked::Prevented => prevented = true,
            Clicked::Nothing => {}
        }
    }
    let (_, field) = focus_after(Region::Page, field, state.ui.kbd);
    state.focus_page(field);
    match link {
        Some(href) if !prevented && field.is_none() => {
            super::follow_link::follow_link(state, &href)
        }
        _ => EventOutcome::Idle,
    }
}
