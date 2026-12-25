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

use alloc::format;
use alloc::string::String;
use nonos_app_skeleton::PaintBuffer;

use nonos_policy_proto::apps::routes::{route_of, DEFAULT, LABELS};
use nonos_policy_proto::apps::OPTIONAL;
use nonos_policy_proto::route::ROUTE_LABELS;
use nonos_policy_proto::Field;
use nonos_toolkit::widgets::{Rect, Row, Scrolled};

use crate::settings::event::app_route::routes;
use crate::settings::state::route_offer::route_taken;
use crate::settings::state::{cached_value, FieldValue, State};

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
    let said = route_words(state, app.bit).unwrap_or_else(|| String::from("--"));
    paint_plain(fb, &said, right_edge(at.x, at.w), at.y as i32 - scroll as i32, at.h);
}

/// The network the app whose switch is `bit` leaves through, in words: its
/// own, or the default of the system named in short ("Default: Tor"), no
/// longer than "System default" so the row holds it at every text size.
/// None when the apps' networks were not read.
pub fn route_words(state: &State, bit: u8) -> Option<String> {
    let route = route_of(routes(state)?, bit);
    if route != DEFAULT {
        return Some(String::from(as_str(LABELS[route as usize])));
    }
    let system = match cached_value(state, Field::NetworkRoute) {
        FieldValue::U8(v) => SHORT.get(route_taken(v) as usize).copied(),
        _ => None,
    };
    Some(system.map_or_else(|| String::from(as_str(LABELS[0])), |s| format!("Default: {s}")))
}

/// The same, as a screen reader says it, where the row's room does not
/// count: "Uses the system's choice: Tor".
pub fn route_said(state: &State, bit: u8) -> Option<String> {
    let route = route_of(routes(state)?, bit);
    let system = match cached_value(state, Field::NetworkRoute) {
        FieldValue::U8(v) => ROUTE_LABELS.get(route_taken(v) as usize).copied(),
        _ => None,
    };
    Some(match system {
        Some(s) if route == DEFAULT => format!("Uses the system's choice: {}", as_str(s)),
        _ => String::from(as_str(LABELS[route as usize])),
    })
}

/// The system's networks in short, in the order of their stored byte
/// (nonos_policy_proto::route): Nym, Tor, Direct.
pub const SHORT: [&str; 3] = ["Nym", "Tor", "Direct"];

/// What the summary row says: how many apps leave through their own network.
pub fn summary(value: u64) -> alloc::string::String {
    match OPTIONAL.iter().filter(|a| route_of(value, a.bit) != 0).count() {
        0 => alloc::string::String::from("All on the default"),
        n => alloc::format!("{n} on their own"),
    }
}
