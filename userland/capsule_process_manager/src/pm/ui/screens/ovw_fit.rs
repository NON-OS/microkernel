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

//! How many of the four cards the top of Overview holds side by side. A card
//! keeps the width its longest line needs, so at a large text size or in a
//! narrow window the last ones go, and each has its own page or the strip
//! along the bottom to say the same.

use nonos_toolkit::widgets::text::mono_width;

use super::super::metrics::{card_metrics, metrics};
use super::super::text::width_of;

pub const CARDS: u32 = 4;

/// The width a card needs for its caption and its widest line.
pub fn card_min() -> u32 {
    let (m, c) = (metrics(), card_metrics());
    let word = |t: &[u8]| width_of(t, m.body_px);
    let caption = word(b"PROCESSOR").max(word(b"ACTIVITY / S")).max(word(b"AUTHORITY"));
    let head = c.card_icon + c.card_label_gap + caption + c.card_pad / 2;
    let line = word(b"interrupts") + c.card_label_gap + mono_width("9.9k", m.body_px);
    let figure = mono_width("9999.9 MB", m.body_px).max(word(b"of 9999.9 MB"));
    c.card_pad + head.max(line.max(figure) + c.card_pad)
}

/// How many cards a pane `w` across shows, and how wide each is.
pub fn cards(w: u32) -> (u32, u32) {
    let (gap, least) = (card_metrics().card_gap, card_min());
    let each = |n: u32| w.saturating_sub(gap * (n - 1)) / n;
    let n = (2..=CARDS).rev().find(|n| each(*n) >= least).unwrap_or(1);
    (n, each(n))
}
