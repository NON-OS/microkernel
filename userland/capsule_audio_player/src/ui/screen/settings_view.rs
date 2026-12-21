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

//! The Settings painter. Every fact on this screen is read back from the
//! capsule itself: the directory the library scanned, the count it found, the
//! resampler output rate and the decoders that were compiled in.

extern crate alloc;

use alloc::format;
use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::{text, Card, Row, SectionHeader, Separator, Switch};

use crate::decode::DECODERS;
use crate::library::{Library, Queue};
use crate::model::PlayerView;
use crate::resample::OUT_RATE;
use crate::ui::geometry::{page_head, Rect};
use crate::ui::hover::Lit;
use crate::ui::icon::Icons;
use crate::ui::marks::slider;
use crate::ui::metrics::{hair, metrics};
use crate::ui::target::Target;

#[path = "settings_stats.rs"]
mod stats;
use stats::counters;

use super::settings::{
    fact_h, facts_body, facts_rect, panel_rect, toggle_row, volume_rect, TOGGLES,
};

/// The line top that centres one line at `px` down `r`.
pub(super) fn mid(r: Rect, px: f32) -> i32 {
    text::centre_top(r.tk().y, r.tk().h, px)
}

fn rule(fb: &mut PaintBuffer, row: Rect) {
    let hr = hair();
    Separator::new().draw(fb, Rect::new(row.x, row.bottom() - hr, row.w, hr).tk());
}

fn fact(fb: &mut PaintBuffer, r: Rect, i: i32, key: &str, value: &str) {
    let h = (r.h / 4).min(fact_h()).max(1);
    let row = r.row(i * h, h);
    let (t, m) = (roles(), metrics());
    text::left(fb, row.tk().x, mid(row, m.label), key, t.muted, m.label);
    text::right(fb, row.right().max(0) as u32, mid(row, m.item), value, t.text, m.item);
    rule(fb, row);
}

fn playback(fb: &mut PaintBuffer, r: Rect, v: &PlayerView, lit: &Lit) {
    Card::new().title("Playback").draw(fb, panel_rect(r).tk());
    let states = [v.shuffle, v.repeat, v.muted];
    for (i, label) in TOGGLES.iter().enumerate() {
        let (row, switch) = (toggle_row(r, i).tk(), Switch::new(states[i]));
        let line = Row::new(label).trailing(switch.size().0).state(lit.of(Target::Toggle(i)));
        line.draw(fb, row);
        switch.draw(fb, line.trailing_rect(row));
        rule(fb, toggle_row(r, i));
    }
    Row::new("Volume").draw(fb, toggle_row(r, 3).tk());
    slider(fb, volume_rect(r), v.volume_q15.max(0) as u32, 32768, lit.of(Target::Volume));
}

pub fn paint(
    fb: &mut PaintBuffer,
    icons: &Icons,
    r: Rect,
    v: &PlayerView,
    lib: &Library,
    q: &Queue,
    lit: &Lit,
) {
    let note = "Playback, and what this player can read.";
    SectionHeader::new("Settings").note(note).draw(fb, page_head(r).tk());
    playback(fb, r, v, lit);
    Card::new().title("This capsule").draw(fb, facts_rect(r).tk());
    let f = facts_body(r);
    fact(fb, f, 0, "Library folder", crate::fetch::name::MUSIC_DIR);
    fact(fb, f, 1, "Tracks found", &format!("{}", lib.tracks.len()));
    fact(fb, f, 2, "Output rate", &format!("{OUT_RATE}"));
    fact(fb, f, 3, "Decoders", &DECODERS.join(", "));
    counters(fb, icons, r, lib, q);
}
