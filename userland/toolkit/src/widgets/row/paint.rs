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

//! Painting and hit testing a row, both from `parts`.

use super::geometry::Parts;
use super::wrapped::Lines;
use super::{chevron, Row};
use crate::decorations::Rect;
use crate::design::scale::scale;
use crate::design::size::{CONTROL_RADIUS, LINE_GAP};
use crate::theme::{roles, Opaque};
use crate::widgets::rect::{contains, inset};
use crate::widgets::{draw, text, Surface};

/// The label's, the note's and the value's inks.
type Inks = (Opaque, Opaque, Opaque);

impl Row<'_> {
    /// Paints the state washes, any icon, the label and note, the value, the chevron
    /// and the focus ring. Disabled draws every ink in `disabled` and ignores
    /// the other states.
    pub fn draw(&self, fb: &mut impl Surface, at: Rect) {
        let (p, r, s, st) = (self.parts(at), roles(), scale(), self.state);
        let live = !st.disabled;
        let held = (live && st.pressed).then(|| draw::pressed(r.surface, r.text));
        if let Some(held) = held {
            draw::fill(fb, p.body, held);
        }
        if live && st.selected {
            draw::blend(fb, p.body, r.accent_wash);
        }
        if live && st.hovered {
            draw::blend(fb, p.body, r.hover_wash);
        }
        let ink = |c: Opaque| if live { c } else { r.disabled };
        if let Some((id, sq)) = self.icon.zip(p.icon) {
            draw::icon(fb, id, sq.x, sq.y, sq.w.min(sq.h), ink(r.muted));
        }
        let inks = (ink(r.text), ink(r.muted), ink(self.value_ink.colour(&r)));
        if let Some(lines) = self.wrapped(at) {
            self.paint_wrapped(fb, (&p, &lines, at), inks);
        } else {
            self.paint_lines(fb, &p, inks);
        }
        if self.chevron {
            chevron::paint(fb, p.chevron, ink(r.muted));
        }
        if live && st.focused {
            let (hair, radius) = (s.hair(), s.px(CONTROL_RADIUS));
            draw::focus(fb, inset(p.body, hair), radius, hair.saturating_mul(2), held, st.hovered);
        }
    }

    /// The label, the note and the value a line each, each cut to its column.
    fn paint_lines(&self, fb: &mut impl Surface, p: &Parts, (text_ink, note_ink, value_ink): Inks) {
        let label = text::truncate(self.label, p.label.w, p.px);
        text::left(fb, p.label.x, p.label_top, &label, text_ink, p.px);
        if let Some(note) = self.note {
            let line = text::truncate(note, p.label.w, p.px);
            text::left(fb, p.label.x, p.note_top, &line, note_ink, p.px);
        }
        if let Some(value) = self.value {
            let line = text::truncate(value, p.value.w, p.px);
            let right = p.value.x.saturating_add(p.value.w);
            text::right(fb, right, p.value_top, &line, value_ink, p.px);
        }
    }

    /// The label's lines and under them the note's, and beside them the
    /// value's right-aligned, each stack centred down the row.
    fn paint_wrapped(
        &self,
        fb: &mut impl Surface,
        (p, lines, at): (&Parts, &Lines, Rect),
        (text_ink, note_ink, value_ink): Inks,
    ) {
        let (label_y, value_y) = self.wrapped_tops(lines, p, at);
        let top = |y: u32, i: usize| {
            let y = y.saturating_add(p.lh.saturating_mul(i as u32));
            i32::try_from(y).unwrap_or(i32::MAX)
        };
        for (i, &(s, e)) in lines.label.iter().enumerate() {
            text::left(fb, p.label.x, top(label_y, i), &self.label[s..e], text_ink, p.px);
        }
        let note_y = label_y
            .saturating_add(p.lh.saturating_mul(lines.label.len().max(1) as u32))
            .saturating_add(scale().px(LINE_GAP));
        for (i, &(s, e)) in lines.note.iter().enumerate() {
            let note = self.note.unwrap_or_default();
            text::left(fb, p.label.x, top(note_y, i), &note[s..e], note_ink, p.px);
        }
        let right = p.value.x.saturating_add(p.value.w);
        for (i, &(s, e)) in lines.value.iter().enumerate() {
            let value = self.value.unwrap_or_default();
            text::right(fb, right, top(value_y, i), &value[s..e], value_ink, p.px);
        }
    }

    /// Whether the label, the note and the value are drawn whole at `at`,
    /// with no ellipsis in any of them. A wrapped row is whole when it is
    /// given its `height` and no word is wider than its column.
    pub fn whole(&self, at: Rect) -> bool {
        if self.wrap && self.wrapped(at).is_some() {
            return self.words_fit(at);
        }
        let p = self.parts(at);
        let fits = |t: &str, w: u32| text::width(t, p.px) <= w;
        let lane = |t: Option<&str>| t.is_none_or(|t| fits(t, p.label.w));
        fits(self.label, p.label.w)
            && lane(self.note)
            && self.value.is_none_or(|v| fits(v, p.value.w))
    }

    /// Whether the point lies on the row.
    /// `at` and the point use `draw`'s coordinates: content coordinates when
    /// drawn through `Scrolled`, so pass the pointer's y plus the scroll.
    pub fn hit(&self, at: Rect, x: i32, y: i32) -> bool {
        contains(self.parts(at).body, x, y)
    }
}
