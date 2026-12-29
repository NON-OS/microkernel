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

//! The card the first screens stand on: the name, the ways to begin, a
//! link to connect with and an invitation with its code. One column, no
//! wider than a line reads well, in the middle of the right pane and a
//! little above its centre, on the toolkit's surface with its edge.

use nonos_app_skeleton::PaintBuffer;

use super::metrics::{Metrics, HEADER_H, PAD};
use super::theme::Colors;

/// The widest a card is drawn, at the base text size.
pub const CARD_W: u32 = 520;
/// The space inside a card's edge.
pub const CARD_PAD: u32 = 24;
pub const CARD_RADIUS: u32 = 16;

/// Where a card `inner` high (its content, without its padding) stands
/// in a right pane from `x`, `w` wide and `h` high: (x, y, w, h) of the
/// card itself. Its top is never above the header band, so a card taller
/// than the pane starts there and runs on below.
pub fn card_at(m: Metrics, x: u32, w: u32, h: u32, inner: u32) -> (u32, u32, u32, u32) {
    let width = w.saturating_sub(2 * m.px(PAD)).min(m.px(CARD_W));
    let tall = inner + 2 * m.px(CARD_PAD);
    let floor = m.px(HEADER_H) + m.px(PAD);
    let top = (h.saturating_sub(tall) * 2 / 5).max(floor);
    (x + (w - width) / 2, top, width, tall)
}

/// The inside of a card: where its content starts, and how wide it is.
pub fn inside(m: Metrics, card: (u32, u32, u32, u32)) -> (u32, u32, u32) {
    let pad = m.px(CARD_PAD);
    (card.0 + pad, card.1 + pad, card.2.saturating_sub(2 * pad))
}

/// The card's surface and edge.
pub fn card(fb: &mut PaintBuffer, m: Metrics, c: &Colors, at: (u32, u32, u32, u32)) {
    let r = m.px(CARD_RADIUS).min(at.3 / 2);
    fb.fill_round(at.0, at.1, at.2, at.3, r, c.pane);
    fb.stroke_round(at.0, at.1, at.2, at.3, r, 1, c.rule);
}
