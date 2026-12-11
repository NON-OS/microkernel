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

//! The row of one optional app on the Network page: its name, and the network it
//! leaves through, its own or the system default.

use nonos_app_skeleton::PaintBuffer;
use nonos_policy_proto::apps::routes::{route_of, LABELS};
use nonos_policy_proto::apps::OPTIONAL;
use nonos_toolkit::widgets::{Rect, Row, Scrolled};

use crate::settings::event::app_route::routes;
use crate::settings::state::State;

use super::bytes::as_str;
use super::control_geom::{right_edge, slider_x};
use super::control_str::paint_plain;
use super::hover_look::look;

/// App `index` row at `at`, in content coordinates; `row` is its index
/// among the editable rows of the section, as the cursor and the pointer count.
pub fn paint(fb: &mut PaintBuffer, state: &State, index: u8, scroll: u32, at: Rect, row: usize) {
    let Some(app) = OPTIONAL.get(index as usize) else { return };
    let cursor = state.cursor[state.section.index()] == row;
    let look = look(state, |t| t.on_row(row), cursor);
    let room = right_edge(at.x, at.w) - slider_x(at.x, at.w);
    Row::new(as_str(app.name)).trailing(room).state(look).draw(&mut Scrolled::new(fb, scroll), at);
    let said = routes(state).map_or("--", |r| as_str(LABELS[route_of(r, app.bit) as usize]));
    paint_plain(fb, said, right_edge(at.x, at.w), at.y as i32 - scroll as i32, at.h);
}

/// What the summary row says: how many apps leave through their own network.
pub fn summary(value: u64) -> alloc::string::String {
    match OPTIONAL.iter().filter(|a| route_of(value, a.bit) != 0).count() {
        0 => alloc::string::String::from("All on the default"),
        n => alloc::format!("{n} on their own"),
    }
}
