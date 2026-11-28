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
//! The proof, under the listing's facts: the question with its two keys,
//! then while it is made the stage line in their place, then what came of
//! it, kept until the listing is left.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::theme::{roles, Opaque};
use nonos_toolkit::widgets::{text, Button, Kind, Rect};

use super::bytes::as_str;
use super::metrics::metrics;
use crate::store::proof::proof_said::{again, said, STOPPED};
use crate::store::proof::proof_seq::Phase;
use crate::store::proof::proof_words::{question, working, CHECKED, NOT_NOW, PROVE_IT, READY};
use crate::store::state::State;

/// A key's size and the gap between the keys, the air before the keys,
/// after them and after an outcome, and a body and a small line's step, in
/// logical pixels.
const KEY: (u32, u32, u32) = (112, 26, 16);
const AIR: (u32, u32, u32) = (4, 14, 10);
const STEP: (u32, u32) = (22, 20);

/// Paints and returns the y to carry on from.
pub fn paint(fb: &mut PaintBuffer, state: &State, left: u32, room: u32, top: i32) -> i32 {
    let Some(l) = state.current() else { return top };
    let (p, r, m, s) = (&state.proofs, roles(), metrics(), scale());
    if p.asking.as_deref() == Some(&l.id[..]) {
        let top = lines(fb, &question(&l.name), (r.text_2, m.body_px), (left, room, top));
        let top = lines(fb, CHECKED, (r.muted, m.small_px), (left, room, top));
        let (y, w, h) = ((top + s.px(AIR.0) as i32).max(0) as u32, s.px(KEY.0), s.px(KEY.1));
        /* The primary key filled, as Install is; the quiet one only lettered. */
        let (yes, no) = ([&b"y  "[..], PROVE_IT].concat(), [&b"n  "[..], NOT_NOW].concat());
        Button::new(as_str(&yes)).kind(Kind::Primary).draw(fb, Rect { x: left, y, w, h });
        let x = left + w + s.px(KEY.2);
        Button::new(as_str(&no)).kind(Kind::Plain).draw(fb, Rect { x, y, w, h });
        return (y + h + s.px(AIR.1)) as i32;
    }
    let Some(run) = p.run.as_ref().filter(|run| run.listing == l.id) else { return top };
    let (at, small) = ((left, room, top), |ink: Opaque| (ink, m.small_px));
    let top = match (run.cancelled, working(run.phase), run.phase) {
        (true, ..) => lines(fb, STOPPED, small(r.muted), at),
        (_, Some(line), _) => lines(fb, line, small(r.accent), at),
        (_, None, Phase::Failed(f, past)) => {
            let top = lines(fb, &said(f, &run.name, !run.release.is_empty()), small(r.danger), at);
            again(past).map_or(top, |a| lines(fb, a, small(r.muted), (left, room, top)))
        }
        _ => lines(fb, READY, small(r.ok), at),
    };
    top + s.px(AIR.2) as i32
}

/// `words` wrapped to the pane, two lines at most; the y after them.
fn lines(fb: &mut PaintBuffer, words: &[u8], (ink, px): (Opaque, f32), at: (u32, u32, i32)) -> i32 {
    let ((left, room, mut top), words) = (at, as_str(words));
    let step = scale().px(if px == metrics().body_px { STEP.0 } else { STEP.1 });
    for (start, end) in text::wrap(words, room, px).into_iter().take(2) {
        text::left(fb, left, top, &words[start..end], ink, px);
        top += step as i32;
    }
    top
}
