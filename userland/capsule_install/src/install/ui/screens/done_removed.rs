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

//! After a removal: what was cleared, that the rest of the disk was left as
//! it was, and what the firmware does at the next start. No receipt card:
//! a removal makes no identifiers and reads nothing back.

use nonos_app_skeleton::PaintBuffer;

use crate::install::format::bytes;
use crate::install::state::State;
use crate::install::ui::frame::Body;
use crate::install::ui::widgets::{card, kv};
use crate::install::ui::{text, theme};

/// Lines in the removal card.
const LINES: u32 = 2;

pub fn paint(state: &State, fb: &mut PaintBuffer, b: Body) {
    let Some(o) = state.outcome.as_ref() else { return };
    let m = &b.m;
    let said = "NØNOS is removed: this disk no longer starts it.";
    text::line(fb, b.x, b.y, said, theme::OK, m.body_px);
    let card_y = b.y + m.line_h + m.gap;
    let inner = card(fb, m, b.x, card_y, b.w, m.card_h(LINES), "removal");
    let (x, w) = (b.x + m.inset, b.w - 2 * m.inset);
    let r = kv(fb, m, x, inner, w, "cleared", &bytes(o.bytes_written), false);
    kv(fb, m, x, r, w, "kept", "every other sector, as it was", false);
    let y = card_y + m.card_h(LINES) + m.gap;
    let next = "The firmware passes over the boot entry NØNOS added and starts the next one.";
    text::line(fb, b.x, y, "Press Enter to restart.", theme::FOREGROUND, m.body_px);
    let (said, tone) = match state.notice.as_deref() {
        Some(why) => (why, theme::WARN),
        None => (next, theme::MUTED),
    };
    text::line(fb, b.x, y + m.line_h, said, tone, m.body_px);
}
