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
use super::control_room::room;
use super::field_note::note_of;
use super::hover_look::look;
use super::live_value::{note, resolve};

/// Draws the row of a card at `at`, in content coordinates, through the toolkit
/// row; the control of a field then goes in the room the row leaves for it, and
/// the label and note end short of the value. A label, note or value too
/// wide for its column wraps, in a row `height` tall. `index` is the row among the
/// section cursor stops: the row of the keyboard cursor draws focused, and the
/// pointer draws hovered or pressed.
pub fn paint(fb: &mut PaintBuffer, state: &State, row: &Row, scroll: u32, at: Rect, index: usize) {
    line(state, row, |l| {
        let l = if matches!(row, Row::Live(..)) { l } else { l.state(stop(state, index)) };
        l.draw(&mut Scrolled::new(fb, scroll), at)
    });
    match row {
        Row::Field(f) => control::paint(fb, state, *f, at, scroll, index),
        Row::Access(k) => {
            let look = stop(state, index);
            super::access_row::paint(fb, state, *k, scroll, at, look);
        }
        _ => {}
    }
}

/// How tall the row's wrapped lines stand at `w` wide, or 0 for a row this
/// file does not draw through a line of text. The walker gives a row the
/// taller of this and its band.
pub fn height(state: &State, row: &Row, w: u32) -> u32 {
    line(state, row, |l| l.height(w)).unwrap_or(0)
}

/// Whether every word of the row is drawn at `at`, none cut with an ellipsis.
/// A row this file does not draw through a line of text has none to cut.
/// Asked on the host alone, by settings_screen_proofs.
#[cfg(not(target_os = "none"))]
pub fn whole(state: &State, row: &Row, at: Rect) -> bool {
    line(state, row, |l| l.whole(at)).unwrap_or(true)
}

/// Hands `f` the toolkit row of a field, a live value or an action, in no
/// state yet, wrapping. A field leaves only the room its own control takes.
fn line<R>(state: &State, row: &Row, f: impl FnOnce(ListRow) -> R) -> Option<R> {
    toolkit_row(state, row, |l| f(l.wrap()))
}

fn toolkit_row<R>(state: &State, row: &Row, f: impl FnOnce(ListRow) -> R) -> Option<R> {
    match row {
        Row::Field(field) => {
            let l = ListRow::new(as_str(label_of(*field))).trailing(room(state, *field));
            Some(f(match note_of(*field) {
                Some(n) => l.note(n),
                None => l,
            }))
        }
        Row::Live(label, live) => {
            let (value, tone) = resolve(state, *live);
            let l = ListRow::new(label).value(value.as_str()).value_ink(ink(tone));
            Some(f(match note(state, *live) {
                Some(n) => l.note(n),
                None => l,
            }))
        }
        Row::Action(label, action) => {
            let (value, tone) = super::action_value::resolve(state, *action);
            Some(f(ListRow::new(label).value(value).value_ink(ink(tone))))
        }
        Row::Access(_)
        | Row::Networks
        | Row::Saved
        | Row::Wallpapers
        | Row::BtDevices
        | Row::Station
        | Row::Sent
        | Row::AppRoutes => None,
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
