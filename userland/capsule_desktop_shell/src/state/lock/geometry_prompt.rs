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
//! to its title, its body lines, the field and the buttons.

use super::{Rect4, Unit};

const PANEL_W: u32 = 560;
const PANEL_H: u32 = 340;
const PAD: u32 = 22;
const BTN_W: u32 = 130;
const BTN_H: u32 = 36;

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
    let Unit { u, grow: g } = at.into();
    let u = u.max(1);
    // The title, three body lines and the label, the field and the buttons.
    let (pw, ph) = ((PANEL_W * u).min(ow), (PANEL_H * u + g.date + 6 * g.ui).min(oh));
    let (px, py) = (ox + (ow - pw) / 2, oy + (oh - ph) / 2);
    let pad = (PAD * u).min(pw / 4);
    let (bw, bh) = ((BTN_W * u).min(pw / 2), (BTN_H * u + g.ui).min(ph / 4));
    let by = py + ph.saturating_sub(bh + pad);
    let mid = px + pw / 2;
    let fh = (super::FIELD_H * u + g.ui).min(ph / 4);
    let fy = by.saturating_sub(fh + pad * 2);
    PromptPlaces {
        panel: (px, py, pw, ph),
        field: (px + pad, fy, pw.saturating_sub(2 * pad), fh),
        primary: (mid.saturating_sub(bw + pad / 2), by, bw, bh),
        secondary: (mid + pad / 2, by, bw, bh),
    }
}
