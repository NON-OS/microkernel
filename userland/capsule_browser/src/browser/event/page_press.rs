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
//! Pointer presses sent to the page's scripts: where a press lands, and the
//! pointer and mouse events a press makes (page_input).

use nonos_app_skeleton::InputEvent;
use nonos_qjs::Press;

use crate::browser::dom::node::NodeKind;
use crate::browser::state::State;

use super::mods;

/// A press at page-area point (`x`, `y`) from window event `event`, as
/// the page's events carry it. `button` follows the window's codes: 2 is
/// the second button, 3 or 4 the middle one, anything else the main one.
pub(in crate::browser::event) fn press_at(event: &InputEvent, x: i32, y: i32) -> Press {
    let (button, held) = match event.code {
        2 => (2, 2),
        3 | 4 => (1, 4),
        _ => (0, 1),
    };
    Press { x, y, button, buttons: held, mods: mods(event.flags) }
}

/* The page hears a press on `node` before its click: pointerdown and
 * mousedown with the button held, then pointerup and mouseup. The whole
 * press is sent when the button goes down, as the click is: a touch
 * delivers no release, and a click that waited for one would never come.
 * So mouseup comes before click, as in other browsers, but at once; no
 * mousemove is sent between them, and a drag is not seen. */
pub(in crate::browser::event) fn page_press(state: &mut State, node: usize, press: &Press) {
    let Some(engine) = state.engine.as_ref() else { return };
    let up = Press { buttons: 0, ..*press };
    let mut ran = 0;
    ran += engine.dispatch_press(node as i32, "pointerdown", press);
    ran += engine.dispatch_press(node as i32, "mousedown", press);
    ran += engine.dispatch_press(node as i32, "pointerup", &up);
    ran += engine.dispatch_press(node as i32, "mouseup", &up);
    if ran > 0 {
        state.track.js_dirty = true;
    }
}

/// The body, where a press on no element lands.
pub(in crate::browser::event) fn body(state: &State) -> Option<usize> {
    let dom = state.page_dom.as_ref()?;
    dom.nodes.iter().position(|n| n.kind == NodeKind::Element && n.tag == "body")
}
