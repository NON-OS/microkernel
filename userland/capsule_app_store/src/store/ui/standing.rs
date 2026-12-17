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

//! Where the selected listing stands with this machine.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::theme::{roles, Opaque};
use nonos_toolkit::widgets::text;

use crate::store::gate_by::By;
use crate::store::state::State;
use crate::store::tone::Tone;

use super::bytes::as_str;
use super::gates;
use super::headline::headline;
use super::metrics::metrics;

/// At most this many lines of the sentence: a reason a person must act on
/// is read whole, not cut at the edge of the pane.
const SENTENCE_LINES: usize = 3;

/// The step of a sentence line, the air after the sentence and after the gates,
/// and how far a one-line notice drops what follows, in logical pixels.
const LINE: u32 = 22;
const AFTER_SENTENCE: u32 = 8;
const AFTER_GATES: u32 = 14;
const NOTICE_DROP: u32 = 26;

/// Paints from `span` top, no gate row below its bottom, and returns the
/// y to carry on from. `room` is the width of the pane for text.
pub fn paint(fb: &mut PaintBuffer, state: &State, left: u32, room: u32, span: (i32, i32)) -> i32 {
    let (mut top, bottom) = span;
    let Some(listing) = state.current() else { return top };
    let (m, s) = (metrics(), scale());
    let drop = |logical: u32| s.px(logical) as i32;
    match listing.known.readiness {
        Some(r) => {
            let (line, tone) = headline(state, listing, &r);
            let line = as_str(&line);
            for (start, end) in text::wrap(line, room, m.body_px).into_iter().take(SENTENCE_LINES) {
                text::left(fb, left, top, &line[start..end], ink(tone), m.body_px);
                top += drop(LINE);
            }
            top += drop(AFTER_SENTENCE);
            top = super::tier_path::paint(fb, state, listing, left, room, top);
            /*
             * Where the gates end, not a guess at their height: a guess once
             * put the measurement on top of the last gate.
             */
            let by = By::of(&listing.id, listing.known.vouched);
            top = gates::paint(fb, (left, room), (top, bottom), (&r, by)) + drop(AFTER_GATES);
        }
        /*
         * Asked and not answered, or the market went quiet before this one
         * was asked: say so, rather than "checking" for ever.
         */
        None if listing.known.judged || state.port == 0 => {
            let said = "the market did not say; press r to ask again";
            text::left(fb, left, top, said, roles().danger, m.small_px);
            top += drop(NOTICE_DROP);
        }
        None => {
            text::left(fb, left, top, "checking", roles().muted, m.small_px);
            top += drop(NOTICE_DROP);
        }
    }
    top
}

/// The role a tone of the words of the store is painted in.
pub(super) fn ink(tone: Tone) -> Opaque {
    let r = roles();
    match tone {
        Tone::Muted => r.muted,
        Tone::Accent => r.accent,
        Tone::Ok => r.ok,
        Tone::Danger => r.danger,
    }
}
