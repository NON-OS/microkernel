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

//! Painting and hit testing a navigation item, both from `parts`.

use super::NavItem;
use crate::decorations::Rect;
use crate::design::scale::scale;
use crate::theme::roles;
use crate::widgets::digits::Digits;
use crate::widgets::rect::contains;
use crate::widgets::{draw, text, Surface};

impl NavItem<'_> {
    /// Paints the body, any icon, the label and the focus ring. Active fills
    /// with `accent_wash`, outlines in `accent_edge` and labels in
    /// `accent_text`. Otherwise the label is muted, pressed fills with
    /// `surface` held away from the label's ink and hovered adds `hover_wash` over
    /// that. Disabled draws the label in `disabled` and nothing else. The
    /// icon takes the label's ink; any count is `muted`, or `disabled`.
    pub fn draw(&self, fb: &mut impl Surface, at: Rect) {
        let (p, r, s, st) = (self.parts(at), roles(), scale(), self.state);
        let live = !st.disabled;
        if live && self.active {
            draw::round(fb, p.body, p.radius, r.accent_wash);
            draw::outline(fb, p.body, p.radius, s.hair(), r.accent_edge);
        }
        let held = (live && !self.active && st.pressed).then(|| draw::pressed(r.surface, r.muted));
        if let Some(held) = held {
            draw::round(fb, p.body, p.radius, held);
        }
        if live && !self.active && st.hovered {
            draw::round(fb, p.body, p.radius, r.hover_wash);
        }
        let ink = match (live, self.active) {
            (false, _) => r.disabled,
            (true, true) => r.accent_text,
            (true, false) => r.muted,
        };
        if let Some((id, sq)) = self.icon.zip(p.icon) {
            draw::icon(fb, id, sq.x, sq.y, sq.w.min(sq.h), ink);
        }
        if !self.compact {
            let label = text::truncate(self.label, p.label.w, p.px);
            text::left(fb, p.label.x, p.label_top, &label, ink, p.px);
        }
        if let Some((n, at)) = self.count.zip(p.count) {
            let soft = if live { r.muted } else { r.disabled };
            let end = at.x.saturating_add(at.w);
            text::right(fb, end, p.label_top, Digits::of(n).as_str(), soft, p.px);
        }
        if live && st.focused {
            draw::focus(fb, p.body, p.radius, s.hair().saturating_mul(2), held, st.hovered);
        }
    }

    /// Whether the point lies on the body.
    /// `at` and the point use `draw`'s coordinates: content coordinates when
    /// drawn through `Scrolled`, so pass the pointer's y plus the scroll.
    pub fn hit(&self, at: Rect, x: i32, y: i32) -> bool {
        contains(self.parts(at).body, x, y)
    }
}
