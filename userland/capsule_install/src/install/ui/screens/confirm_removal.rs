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

//! What removing NØNOS clears and keeps, in the plan's place on the confirm
//! screen; or, for a disk whose table does not allow it, why not.

use nonos_app_skeleton::PaintBuffer;

use crate::install::state::State;
use crate::install::ui::metrics::Metrics;
use crate::install::ui::theme;
use crate::install::ui::widgets::{card, kv};
use crate::install::ui::wrap::{paragraph, Ink};

/// What a removal clears, in the order it clears it (`nonos_disk::remove`).
const CLEARED: [(&str, &str); 5] = [
    ("boot partition", "its boot sectors, so it no longer starts NØNOS"),
    ("store", "its header"),
    ("disk plan", "the plan and the key header"),
    ("data volume", "its header ring, so nothing opens it"),
    ("partition tables", "both, the primary last"),
];

/// Lines the card for a disk that cannot have NØNOS removed holds.
const REFUSED_LINES: u32 = 3;

/// Paints the card at `y` and returns how many lines it holds.
pub fn removal_card(
    state: &State,
    fb: &mut PaintBuffer,
    m: &Metrics,
    x: u32,
    y: u32,
    w: u32,
) -> u32 {
    match &state.removal {
        Some(Ok(())) => {
            let lines = CLEARED.len() as u32 + 1;
            let mut r = card(fb, m, x, y, w, m.card_h(lines), "what is cleared");
            let (ix, iw) = (x + m.inset, w - 2 * m.inset);
            for (label, value) in CLEARED {
                r = kv(fb, m, ix, r, iw, label, value, false);
            }
            kv(fb, m, ix, r, iw, "kept", "every other sector: this is not a secure wipe", false);
            lines
        }
        Some(Err(why)) => {
            let h = m.card_h(REFUSED_LINES);
            let inner = card(fb, m, x, y, w, h, "NØNOS cannot be removed from this disk");
            paragraph(fb, x + m.inset, inner, w - 2 * m.inset, why, Ink::body(m, theme::DANGER));
            REFUSED_LINES
        }
        None => 0,
    }
}
