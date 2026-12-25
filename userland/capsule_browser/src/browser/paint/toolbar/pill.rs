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

use alloc::string::String;

use nonos_app_skeleton::PaintBuffer;

use super::address::{self, Address};
use crate::browser::net::mixnet::standing;
use crate::browser::omnibox::{Focus, LineEdit};
use crate::browser::paint::toolbar::route::route_of;
use crate::browser::state::{State, View};
use crate::browser::ui::toolbar_geom::{Part, ToolbarGeom};

/* The address field from the window's state (address.rs draws it). Over
 * the start page its search pill is the field typed in, so this one stays
 * a plain placeholder there: never two carets or a stale copy, and no
 * notice of a page that is not on show. */
pub(super) fn paint(state: &State, g: &ToolbarGeom, fb: &mut PaintBuffer) {
    let home = state.on_start;
    let blank = LineEdit::new();
    let (ed, off) = match home {
        true => (&blank, 0),
        false => (&state.ui.omnibox, state.ui.text_off),
    };
    let said = network_words();
    let a = Address {
        ed,
        focused: !home && state.ui.kbd == Focus::Omnibox,
        off,
        secure: state.view == View::Page && state.ui.current_url.starts_with("https://"),
        doubt: state.ui.doubt.filter(|_| !home),
        truncated: state.ui.truncated,
        route: route_of(state),
        route_lit: state.ui.bar.state(Part::Route),
        network: said.as_ref().map(|(long, short)| (long.as_str(), short.as_str())),
        insecure: !home && state.view == View::Page && state.ui.current_url.starts_with("http://"),
    };
    address::paint(fb, g, &a);
}

/* How the chosen network stands, in the bar's words, and for how long it
 * has been connecting (net/mixnet/standing.rs). */
fn network_words() -> Option<(String, String)> {
    standing::said(crate::browser::net::mixnet::chosen())
}
