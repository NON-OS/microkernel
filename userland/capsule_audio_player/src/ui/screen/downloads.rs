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

//! Downloads: every MP3 link the person asked for, newest last, each with
//! how far it has got and what can be done with it: cancel one running or
//! waiting, resume one the network stopped, play one that is in, remove a
//! finished one. With none, the page says how to add music.

extern crate alloc;

use alloc::vec::Vec;
use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::{text, Card, Kind, SectionHeader};

use crate::fetch::list::{Row, State};
use crate::ui::drawn::labelled;
use crate::ui::fmt::count;
use crate::ui::geometry::{page_head, Rect};
use crate::ui::hover::Lit;
use crate::ui::icon::{Glyph, Icons};
use crate::ui::metrics::{line_h, metrics, px};
use crate::ui::target::Target;

use super::downloads_geom::{clear_rect, empty_rect, row_rect, visible, CLEAR};

#[path = "downloads_row.rs"]
mod row;
use row::{badge, one};

/// Whether the page offers Clear finished.
pub fn any_finished(rows: &[Row]) -> bool {
    rows.iter().any(|r| !matches!(r.state, State::Queued | State::Running | State::Stopping))
}

pub fn paint(fb: &mut PaintBuffer, icons: &Icons, r: Rect, rows: &[Row], scroll: usize, lit: &Lit) {
    let running = rows.iter().filter(|r| matches!(r.state, State::Running | State::Queued)).count();
    let sub = if rows.is_empty() {
        alloc::string::String::from(
            "MP3 links you paste into Search download here, over the network you chose.",
        )
    } else if running > 0 {
        count(running, "download in progress", "downloads in progress")
    } else {
        alloc::string::String::from("All done. Finished downloads are in /home/nonos/music.")
    };
    SectionHeader::new("Downloads").note(&sub).draw(fb, page_head(r).tk());
    if any_finished(rows) {
        let look = lit.of(Target::ClearFinished);
        labelled(fb, icons, clear_rect(r), CLEAR, None, Kind::Secondary, look);
    }
    if rows.is_empty() {
        empty(fb, icons, r);
        return;
    }
    for slot in 0..visible(r) {
        let Some(row) = rows.get(scroll + slot) else { break };
        one(fb, icons, row_rect(r, slot), row, |k| lit.of(Target::Fetch(scroll + slot, k)));
    }
}

/// No downloads yet: how music gets here.
fn empty(fb: &mut PaintBuffer, icons: &Icons, r: Rect) {
    let (body, t, m) = (empty_rect(r), roles(), metrics());
    let (s3, s6, copy) = (m.s3, m.s6, m.body);
    Card::new().draw(fb, body.tk());
    let b = Rect::new(body.x + s6, body.y + s6, px(56), px(56));
    badge(fb, icons, b, (Glyph::Download, px(28), px(14) as u32), t.accent.argb());
    let tx = b.right() + s6;
    let tw = (body.right() - s6 - tx).max(0) as u32;
    let mut y = body.y + s6;
    text::left(fb, tx as u32, y, "Bring your own music", t.text, m.item);
    y += line_h(m.item) + s3;
    let lines = [
        "1.  Copy the link to an MP3 file.",
        "2.  Press / or click Search, then Ctrl+V and Enter.",
        "3.  It downloads over Tor or Nym into /home/nonos/music and plays.",
        "Files you copy into /home/nonos/music appear in the Library too.",
    ];
    for l in lines {
        let line = text::truncate(l, tw, copy);
        let top = text::centre_top(y.max(0) as u32, line_h(copy) as u32, copy);
        text::left(fb, tx as u32, top, &line, t.text_2, copy);
        y += line_h(copy) + s3 / 2;
    }
}
