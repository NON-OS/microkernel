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
//! Enter or Space on the element Tab reached: the click a press there makes.

use alloc::string::ToString;

use nonos_app_skeleton::EventOutcome;
use nonos_qjs::Press;

use crate::browser::layout::boxmodel::css_px;
use crate::browser::state::State;

use super::click_on::{click_on, Clicked};

/* Enter or Space on the element Tab brought the keyboard to: the click a
 * press there makes, with the same listeners and the same default action,
 * then the link it sits in followed when nothing else took the click. A
 * keyboard click carries no button and lands at the element's centre. The
 * keyboard stays on the element, so Tab goes on from it. */
pub(super) fn activate(state: &mut State, id: usize) -> EventOutcome {
    let Some(dom) = state.page_dom.as_ref() else { return EventOutcome::Idle };
    let href = dom.link_of(id).map(|h| h.to_string());
    let [x, y, w, h] = dom.focus_box(id).unwrap_or([0; 4]);
    let top = css_px(state.scroll.min(i32::MAX as u32) as i32);
    let press = Press { x: x + w / 2, y: y + h / 2 - top, button: 0, buttons: 0, mods: 0 };
    match click_on(state, id, true, &press) {
        Clicked::Done | Clicked::Prevented => EventOutcome::Repaint,
        Clicked::Field(f) => {
            state.focus_page(Some(f));
            EventOutcome::Repaint
        }
        Clicked::Nothing => match href {
            Some(href) => super::follow_link::follow_link(state, &href),
            None => EventOutcome::Idle,
        },
    }
}
