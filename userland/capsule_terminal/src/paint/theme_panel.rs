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

//! The theme picker's panel: a row a theme, its name and six swatches of its
//! own colours (background, text, accent, path, success, failure), the one on
//! show marked; drawn where Tab's list goes, beside the prompt.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::theme::derive::opaque;
use nonos_toolkit::theme::roles;

use crate::layout::Layout;
use crate::paint::constants::text_left;
use crate::paint::line_text::text;
use crate::paint::metrics::Metrics;
use crate::paint::shade::elevate;
use crate::term::complete_list::top;
use crate::term::theme::choice::{resolve, COUNT};
use crate::term::theme::types::Theme;
use crate::term::theme_pick::{Pick, NAMES};

/// Cells for the name column, and for each swatch.
const NAME_CELLS: u32 = 8;
const SWATCH_CELLS: u32 = 3;

pub fn draw(pick: &Pick, fb: &mut PaintBuffer, l: &Layout, m: Metrics, t: &Theme) {
    let (s, lines) = (scale(), u32::from(COUNT));
    let (edge, inset, rim) = (s.px(super::complete_panel::PANEL_EDGE), s.px(INSET), s.hair());
    let y0 = top(l.input.y, m.lh, lines, l.body.y, l.footer.y);
    let x = l.input.x + text_left();
    let w = (2 + NAME_CELLS + 6 * SWATCH_CELLS) * m.adv;
    fb.fill_rect(x - edge, y0, w + 2 * edge, lines * m.lh, elevate(t.bg, 14));
    fb.fill_rect(x - edge, y0, s.px(super::complete_panel::STRIPE_W), lines * m.lh, t.accent);
    for i in 0..COUNT {
        let y = y0 + u32::from(i) * m.lh;
        let on = i == pick.at;
        if on {
            let lit = edge - s.px(super::complete_panel::STRIPE_W);
            fb.fill_rect(x - lit, y, w + edge + lit, m.lh, elevate(t.bg, 26));
            text(fb, x, y, b">", t.accent, m.adv, m.px);
        }
        let name = NAMES.get(usize::from(i)).copied().unwrap_or(b"?");
        text(fb, x + 2 * m.adv, y, name, if on { t.accent } else { t.fg }, m.adv, m.px);
        let th = resolve(i).0;
        let sw = [th.bg, th.fg, th.accent, th.path, th.ok, th.err];
        let (sw_w, sw_h) = ((SWATCH_CELLS - 1) * m.adv, m.lh.saturating_sub(2 * inset));
        for (k, c) in sw.iter().enumerate() {
            let sx = x + (2 + NAME_CELLS + k as u32 * SWATCH_CELLS) * m.adv;
            fb.fill_rect(sx, y + inset, sw_w, sw_h, roles().border.argb());
            let (iw, ih) = (sw_w.saturating_sub(2 * rim), sw_h.saturating_sub(2 * rim));
            fb.fill_rect(sx + rim, y + inset + rim, iw, ih, opaque(*c));
        }
    }
}

/// How far, in logical pixels, a swatch sits in from its row's top and bottom.
const INSET: u32 = 3;
