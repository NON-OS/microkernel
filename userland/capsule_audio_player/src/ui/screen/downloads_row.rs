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
//! One download's row: its name, how far it has got, its state badge and the
//! buttons for what can be done with it (downloads).

use super::Vec;
use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::theme::derive::with_alpha;
use nonos_toolkit::theme::{roles, Translucent};
use nonos_toolkit::widgets::{draw, text, Card, Kind, Progress, State as Look};

use crate::fetch::list::{Act, Row, State};
use crate::fetch::row_text::{label, permille, status};
use crate::ui::drawn::{glow, labelled};
use crate::ui::geometry::Rect;
use crate::ui::icon::{Glyph, Icons};
use crate::ui::metrics::{line_h, metrics, px};

use super::super::downloads_geom::buttons;

/// The badge `b`, its corners `rad`, holding `glyph` at `size` on a wash of
/// `tint`.
pub(super) fn badge(
    fb: &mut PaintBuffer,
    icons: &Icons,
    b: Rect,
    (glyph, size, rad): (Glyph, i32, u32),
    tint: u32,
) {
    draw::round(fb, b.tk(), rad, Translucent::new(with_alpha(tint, 0x22)));
    icons.centred(fb, b, size, glyph, tint);
}

pub(super) fn one(
    fb: &mut PaintBuffer,
    icons: &Icons,
    rr: Rect,
    row: &Row,
    look: impl Fn(usize) -> Look,
) {
    let (t, m) = (roles(), metrics());
    let (s4, item) = (m.s4, m.item);
    Card::new().draw(fb, rr.tk());
    let (glyph, tint) = match row.state {
        State::Done(_) => (Glyph::Check, t.ok),
        State::Failed { resumable: false, .. } => (Glyph::Close, t.danger),
        _ => (Glyph::Download, t.accent),
    };
    let b = Rect::new(rr.x + s4, rr.cy() - px(22), px(44), px(44));
    badge(fb, icons, b, (glyph, px(22), px(12) as u32), tint.argb());

    let labels: Vec<&str> = row.acts().iter().map(|&a| label(a)).collect();
    let left_of_buttons = buttons(rr, &labels).last().map_or(rr.right() - s4, |(_, b)| b.x - s4);
    let tx = b.right() + s4;
    let tw = (left_of_buttons - tx).max(0) as u32;
    let top = rr.y + s4;
    text::left(fb, tx as u32, top, &text::truncate(&row.name, tw, item), t.text, item);
    let said = status(row);
    let ink = match row.state {
        State::Failed { .. } => t.danger,
        State::Done(_) => t.ok,
        _ => t.text_2,
    };
    let line = text::truncate(&said, tw, m.secondary);
    text::left(fb, tx as u32, top + line_h(item) + px(2), &line, ink, m.secondary);
    if matches!(row.state, State::Running | State::Stopping) {
        let bar = Rect::new(tx, rr.bottom() - s4 - px(6), tw as i32, px(8)).tk();
        Progress::new(permille(row).unwrap_or(0), 1000).draw(fb, bar);
    }
    for (k, b) in buttons(rr, &labels) {
        let lead = matches!(row.acts()[k], Act::Play | Act::Resume);
        if lead {
            glow(fb, b);
        }
        let kind = if lead { Kind::Primary } else { Kind::Secondary };
        labelled(fb, icons, b, labels[k], None, kind, look(k));
    }
}
