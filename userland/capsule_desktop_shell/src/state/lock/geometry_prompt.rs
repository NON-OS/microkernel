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

//! The passphrase prompt on the first output, in drawing pixels: its panel,
//! field and two buttons, the panel taller by what the chosen Text size adds
//! to its title, its body lines, the field and the buttons, and the panel
//! and the buttons wider by the Text size itself, up to the screen less a
//! margin, so their words read whole at every size.

use super::{Rect4, Unit};

const PANEL_W: u32 = 560;
const PANEL_H: u32 = 340;
const PAD: u32 = 22;
const BTN_W: u32 = 130;
const BTN_H: u32 = 36;
/// What the prompt leaves of the screen each side when the Text size would
/// make it wider than the screen.
const MARGIN: u32 = 24;

/// The passphrase prompt on the first output: its panel, field and two
/// buttons (the step, then Not now or Cancel).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PromptPlaces {
    pub panel: Rect4,
    pub field: Rect4,
    pub primary: Rect4,
    pub secondary: Rect4,
}

pub fn prompt(out: Rect4, at: impl Into<Unit>) -> PromptPlaces {
    let (ox, oy, ow, oh) = out;
    let at: Unit = at.into();
    let (g, s) = (at.grow, |v: u32| at.px(v));
    // The title, three body lines and the label, the field and the buttons.
    let pw = at.wide(PANEL_W).min(ow.saturating_sub(2 * s(MARGIN))).max(s(PANEL_W).min(ow));
    let ph = (s(PANEL_H) + g.date + 6 * g.ui).min(oh);
    let (px, py) = (ox + (ow - pw) / 2, oy + (oh - ph) / 2);
    let pad = s(PAD).min(pw / 4);
    let (bw, bh) = (at.wide(BTN_W).min(pw / 2), (s(BTN_H) + g.ui).min(ph / 4));
    let by = py + ph.saturating_sub(bh + pad);
    let mid = px + pw / 2;
    let fh = (s(super::FIELD_H) + g.ui).min(ph / 4);
    let fy = by.saturating_sub(fh + pad * 2);
    PromptPlaces {
        panel: (px, py, pw, ph),
        field: (px + pad, fy, pw.saturating_sub(2 * pad), fh),
        primary: (mid.saturating_sub(bw + pad / 2), by, bw, bh),
        secondary: (mid + pad / 2, by, bw, bh),
    }
}
