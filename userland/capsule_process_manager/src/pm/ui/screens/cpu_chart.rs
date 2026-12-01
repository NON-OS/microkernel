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

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::theme::{roles, Opaque};
use nonos_toolkit::widgets::Separator;

use crate::pm::state::State;

use super::super::chrome::Rect;
use super::super::metrics::{card_metrics, metrics};
use super::super::spark;
use super::super::text;
use super::cpu::panel;

// Gridlines the eye reads a percentage off, soft toolkit separators, and the
// saturation threshold marked in danger, an opaque dash, so fill_rect is
// correct for it.
const GRID: [u32; 3] = [25, 50, 75];
const SATURATION: u32 = 95;
const DASH: u32 = 6;

pub(super) fn paint(state: &State, fb: &mut PaintBuffer, r: &Rect, h: u32) {
    let (c, rect) = (roles(), Rect { x: r.x, y: r.y, w: r.w, h });
    let (top, pad, hair) =
        (panel(fb, &rect, b"TOTAL LOAD"), card_metrics().panel_pad, scale().hair());
    let (x, w) = (r.x + pad, r.w.saturating_sub(pad * 2));
    let py = top + pad;
    let ph = (r.y + h).saturating_sub(py + pad);
    for pct in GRID {
        let y = py + ph - ph * pct / 100;
        Separator::new().soft().draw(fb, Rect { x, y, w, h: hair });
    }
    spark::cpu(fb, x, py, w, ph, &state.history.total, c.accent);
    /*
     * The part of busy that was the processes' own code, drawn over it: the
     * gap between the two lines is the kernel working on their behalf.
     */
    spark::rate(fb, &Rect { x, y: py, w, h: ph }, &state.history.user, 100, c.ok);
    let sat = py + ph - ph * SATURATION / 100;
    dashed(fb, x, sat, w, c.danger);
    text::left(fb, x, sat + scale().px(DASH), b"SATURATION", c.danger, metrics().body_px);
    super::cpu_legend::legend(state, fb, &rect);
}

// Dashed rather than solid, because saturation is a threshold the load may
// cross, not a value the chart plots.
fn dashed(fb: &mut PaintBuffer, x: u32, y: u32, w: u32, ink: Opaque) {
    let (s, mut px) = (scale(), x);
    let dash = s.px(DASH);
    while px + dash < x + w {
        fb.fill_rect(px, y, dash, s.hair(), ink.argb());
        px += dash * 2;
    }
}
