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
//! The ink of the duration beside a command block.
//! The library's counters on the Settings screen: tracks, queue and the
//! store they come from, each a tile, and the store's meter (settings_view).

use super::format;
use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::theme::derive::with_alpha;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::{text, Card, Progress, Separator, Tone};

use crate::decode::DECODERS;
use crate::library::{Library, Queue};
use crate::ui::geometry::Rect;
use crate::ui::icon::{Glyph, Icons};
use crate::ui::metrics::{hair, line_h, metrics, px};

use super::super::settings::{meter_rect, tiles_rect};
use super::mid;

/// A counter's tile: its glyph, its name and its value, on a card.
fn stat_tile(fb: &mut PaintBuffer, icons: &Icons, r: Rect, value: &str, label: &str, g: Glyph) {
    let (t, m, side) = (roles(), metrics(), px(20));
    let (lp, dp) = (m.label, m.data);
    Card::new().draw(fb, r.tk());
    let inner = r.pad(m.s4, (r.h - side).max(0) / 2);
    let mark = Rect::new(inner.x, inner.y, side, side);
    icons.draw(fb, mark, g, with_alpha(t.accent.argb(), 0xCC));
    let lx = inner.x + side + m.s3;
    let name = label.to_ascii_uppercase();
    text::left(fb, lx.max(0) as u32, inner.y + (side - line_h(lp)) / 2, &name, t.muted, lp);
    let vr = Rect::new(lx, inner.y + (side - line_h(dp)) / 2, inner.right() - lx, line_h(dp));
    text::right(fb, vr.right().max(0) as u32, mid(vr, dp), value, t.text, dp);
}

/// How much of the library is queued, as a bar on a card.
fn storage_meter(fb: &mut PaintBuffer, r: Rect, used: u32, total: u32, used_label: &str) {
    let (t, m) = (roles(), metrics());
    let label = m.label;
    Card::new().draw(fb, r.tk());
    let inner = r.pad(m.s4, m.s4);
    text::left(fb, inner.tk().x, inner.y, "STORAGE", t.muted, label);
    let top = text::centre_top(inner.tk().y, line_h(label) as u32, label);
    text::right(fb, inner.right().max(0) as u32, top, used_label, t.text, label);
    let bar = Rect::new(inner.x, inner.bottom() - px(10), inner.w, px(8));
    let pct = if total == 0 { 0 } else { (used * 100 / total).min(100) };
    let tone = [Tone::Ok, Tone::Accent, Tone::Warn][usize::from(pct > 40) + usize::from(pct > 80)];
    Progress::new(pct, 100).tone(tone).draw(fb, bar.tk());
    let rule = Rect::new(bar.x, bar.y - m.s3 - px(2), inner.w, hair());
    Separator::new().soft().draw(fb, rule.tk());
}

pub(super) fn counters(fb: &mut PaintBuffer, icons: &Icons, r: Rect, lib: &Library, q: &Queue) {
    let t = tiles_rect(r);
    let queued = q.items().len() as u32;
    let total = lib.tracks.len() as u32;
    let s2 = metrics().s2;
    let h = (t.h - s2 * 2) / 3;
    let cell = |i: i32| Rect::new(t.x, t.y + i * (h + s2), t.w, h);
    stat_tile(fb, icons, cell(0), &format!("{total}"), "Indexed", Glyph::Note);
    stat_tile(fb, icons, cell(1), &format!("{queued}"), "Queued", Glyph::Plus);
    stat_tile(fb, icons, cell(2), &format!("{}", DECODERS.len()), "Decoders", Glyph::Check);
    storage_meter(fb, meter_rect(r), queued, total.max(1), &format!("{queued} queued"));
}
