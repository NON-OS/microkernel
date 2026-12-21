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
//! The rail's up-next queue: a heading, then a row per queued track with its
//! cover, title and artist, the one playing selected (rail).

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::{text, Row, Separator, State as Look};

use crate::library::{Library, Queue};
use crate::ui::art::cover;
use crate::ui::geometry::Rect;
use crate::ui::hover::Lit;
use crate::ui::metrics::{cap_h, hair, metrics, px};
use crate::ui::target::Target;

use super::super::rail_geom::{body, head_rect, qrow_h, queue_row, queue_visible};
use super::mid;

/// The queue under the transport, in `r`, `playing` the title on now.
pub(super) fn up_next(
    fb: &mut PaintBuffer,
    r: Rect,
    (lib, queue): (&Library, &Queue),
    playing: &str,
    lit: &Lit,
) {
    let (th, m, hr) = (roles(), metrics(), hair());
    let (ink, muted) = (th.text, th.muted);
    let b = body(r);
    let bx = b.x.max(0) as u32;
    let qh = head_rect(r);
    let secondary = m.secondary;
    text::left(fb, bx, mid(qh, secondary), "Up next", ink, secondary);
    Separator::new().draw(fb, Rect::new(b.x, qh.bottom() - hr, b.w, hr).tk());

    let items = queue.items();
    let shown = queue_visible(r).min(items.len());
    for i in 0..shown {
        let row = queue_row(r, i);
        let Some(t) = lib.get(items[i]) else { continue };
        let selected = t.title == playing;
        Row::new("").state(Look { selected, ..lit.of(Target::Queue(i)) }).draw(fb, row.tk());
        let thumb = Rect::new(row.x + m.s2, row.cy() - px(16), px(32), px(32));
        cover(fb, thumb, &t.title, px(7) as u32);
        let tx = thumb.right() + m.s3;
        let tw = (row.right() - m.s3 - tx).max(0) as u32;
        let top = row.cy() - cap_h(secondary) - m.s1;
        text::left(fb, tx as u32, top, &text::truncate(&t.title, tw, secondary), ink, secondary);
        let artist = text::truncate(&t.artist, tw, m.label);
        text::left(fb, tx as u32, row.cy() + m.s1, &artist, muted, m.label);
    }
    if shown == 0 {
        let empty = Rect::new(b.x, queue_row(r, 0).y, b.w, qrow_h());
        text::centre(fb, empty.tk(), mid(empty, m.item), "Queue is empty", th.muted, m.item);
    }
}
