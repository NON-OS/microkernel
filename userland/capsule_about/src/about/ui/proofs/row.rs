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

//! One line: its mark, its name, its value, and its state in words.

use alloc::string::String;

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::theme::{roles, Opaque};
use nonos_toolkit::widgets::text::{centre_top, left, mono_left, mono_width, truncate};

use super::ink;
use super::sizes::{wide, Sizes};
use super::type_::fill;
use crate::about::data::proofs::judge::state::State;

pub struct Line {
    pub label: String,
    pub value: String,
    pub word: &'static str,
    /// `None` for a line that is a way in and claims nothing.
    pub state: Option<State>,
}

/// Where the value starts, as a part of the width.
const VALUE_AT: f32 = 0.40;

pub fn paint(fb: &mut PaintBuffer, y: i32, w: u32, l: &Line, chosen: bool, s: &Sizes) {
    let r = roles();
    // The chosen line is a full band, in amber when what it says failed.
    let band = match l.state {
        Some(State::Failed) => ink::of(State::Failed),
        _ => r.accent,
    };
    let on = |ink| if chosen { r.on_accent } else { ink };
    if chosen {
        let edge = s.pad / 2;
        fill(fb, (edge, y), (w.saturating_sub(edge * 2), s.row_h), band);
    }
    let x = s.pad + s.mark + s.gap;
    if let Some(state) = l.state {
        let ground = if chosen { band } else { r.bg };
        let at = (s.pad, y + ((s.row_h - s.mark) / 2) as i32);
        mark(fb, at, state, (on(ink::of(state)), ground), s);
    }
    let right = w.saturating_sub(s.pad);
    let mid = |px| y + centre_top(0, s.row_h, px);
    let word_w = wide(l.word, s.label);
    let word_x = right.saturating_sub(word_w);
    left(fb, word_x, mid(s.label), l.word, on(l.state.map_or(r.muted, ink::of)), s.label);
    let value_x = (w as f32 * VALUE_AT) as u32;
    let label_ink = if l.state == Some(State::Proven) { r.text } else { r.text_2 };
    let fits = value_x + mono_width(&l.value, s.value) + s.gap <= word_x;
    let label_to = if fits && !l.value.is_empty() { value_x } else { word_x };
    let label = truncate(&l.label, label_to.saturating_sub(x + s.gap), s.label);
    left(fb, x, mid(s.label), &label, on(label_ink), s.label);
    // A value that does not fit is on the page of the line, whole. Half a
    // hash here would only look like one.
    if fits {
        mono_left(fb, value_x, mid(s.value), &l.value, on(r.text_2), s.value);
    }
}

/// A full square for proven and for failed, told apart by colour and by the
/// word at the end of the line; an open one for everything not settled.
pub fn mark(
    fb: &mut PaintBuffer,
    (x, y): (u32, i32),
    state: State,
    (ink, ground): (Opaque, Opaque),
    s: &Sizes,
) {
    let m = s.mark;
    fill(fb, (x, y), (m, m), ink);
    if matches!(state, State::Proven | State::Failed) {
        return;
    }
    let edge = (s.hair * 2).min(m / 3);
    let hole = m - edge * 2;
    fill(fb, (x + edge, y + edge as i32), (hole, hole), ground);
}
