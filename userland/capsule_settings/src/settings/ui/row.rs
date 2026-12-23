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

use nonos_app_skeleton::PaintBuffer;
use nonos_policy_proto::label_of;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::widgets::{Ink, Rect, Row as ListRow, Scrolled, Separator, State as Look};

use crate::settings::schema::rows::{Row, Tone};
use crate::settings::state::State;

use super::bytes::as_str;
use super::control;
use super::control_geom::{right_edge, slider_x};
use super::control_room::room;
use super::field_note::note_of;
use super::hover_look::look;
use super::live_value::{note, resolve};

/// Draws the row of a card at `at`, in content coordinates, through the toolkit
/// row; the control of a field then goes in the room the row leaves for it, and
/// the label and note end short of the value. `index` is the row among the
/// section cursor stops: the row of the keyboard cursor draws focused, and the
/// pointer draws hovered or pressed.
pub fn paint(fb: &mut PaintBuffer, state: &State, row: &Row, scroll: u32, at: Rect, index: usize) {
    match row {
        Row::Field(f) => {
            let column = right_edge(at.x, at.w) - slider_x(at.x, at.w);
            let line = ListRow::new(as_str(label_of(*f)));
            let line = line.trailing(column.max(room(state, *f))).state(stop(state, index));
            let line = note_of(*f).map_or(line, |n| line.note(n));
            line.draw(&mut Scrolled::new(fb, scroll), at);
            control::paint(fb, state, *f, at, scroll, index);
        }
        Row::Live(label, live) => {
            let (value, tone) = resolve(state, *live);
            let line = ListRow::new(label).value(value.as_str()).value_ink(ink(tone));
            let line = note(state, *live).map_or(line, |n| line.note(n));
            line.draw(&mut Scrolled::new(fb, scroll), at);
        }
        Row::Action(label, action) => {
            let (value, tone) = super::action_value::resolve(state, *action);
            let line = ListRow::new(label).value(value).value_ink(ink(tone));
            line.state(stop(state, index)).draw(&mut Scrolled::new(fb, scroll), at);
        }
        Row::Access(k) => {
            let look = stop(state, index);
            super::access_row::paint(fb, state, *k, scroll, at, look);
        }
        Row::Networks
        | Row::Saved
        | Row::Wallpapers
        | Row::BtDevices
        | Row::Station
        | Row::Sent
        | Row::AppRoutes => {}
    }
}

/// The look of the cursor stop `index`: focused under the keyboard cursor,
/// hovered or pressed under the pointer.
fn stop(state: &State, index: usize) -> Look {
    let cursor = state.cursor[state.section.index()] == index;
    look(state, |t| t.on_row(index), cursor)
}

/// The toolkit ink the tone of a live value reads in.
pub(super) fn ink(tone: Tone) -> Ink {
    match tone {
        Tone::Ok => Ink::Ok,
        Tone::Warn => Ink::Warn,
        Tone::Idle => Ink::Muted,
    }
}

/// The line under a row, at the content of the row `y`.
pub(super) fn hairline(
    fb: &mut PaintBuffer,
    scroll: u32,
    card_x: u32,
    card_w: u32,
    y: u32,
    row_h: u32,
) {
    let hair = scale().hair();
    let w = card_w.saturating_sub(hair * 2);
    let at = Rect { x: card_x + hair, y: y + row_h - hair, w, h: hair };
    Separator::new().draw(&mut Scrolled::new(fb, scroll), at);
}
