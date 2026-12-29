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
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::text::clip;
use nonos_toolkit::widgets::Separator;

use super::super::chrome::Rect;
use super::super::matrix_geom::{self as geom, MATRIX};
use super::super::text;
use super::super::tint::cap_tint;

// An abbreviated header is only honest if the full name is on screen, so the
// strip under the grid pairs each one with the name format_caps::CAP_TABLE gives it,
// in as many columns as the widest pair allows. The abbreviation keeps its column
// colour; the spelt-out name is muted, because the eye is meant to come here once
// and then stop.
pub fn paint(fb: &mut PaintBuffer, laid: &geom::Laid) {
    let r = &laid.pane;
    let (c, s, px) = (roles(), scale(), laid.legend_px);
    let (y, hair, pair_gap) = (r.y + geom::grid_h(r.w, r.h), s.hair(), s.px(geom::LEGEND_PAIR_GAP));
    Separator::new().draw(fb, Rect { x: r.x + hair, y, w: r.w.saturating_sub(hair * 2), h: hair });
    for ((bit, short), &slot) in MATRIX.iter().zip(&laid.slots) {
        let after =
            text::left(fb, slot.x, slot.y, short, cap_tint(*bit).colour(&c), px).max(0) as u32;
        let used = after.saturating_sub(slot.x) + pair_gap;
        let full =
            clip(text::valid(geom::full_name(*bit)), slot.w.saturating_sub(used), px).as_bytes();
        text::left(fb, after + pair_gap, slot.y, full, c.muted, px);
    }
}
