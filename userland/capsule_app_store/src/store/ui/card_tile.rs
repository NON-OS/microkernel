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
//! A card's tile: the listing's logo when the market served one, else a
//! NONOS icon for its kind, both on a plain square, else its initial in a
//! pill, washed in the accent for a NONOS listing so the namespaces are
//! told apart before a word is read.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::design::size::CONTROL_RADIUS;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::{draw, Pill, Rect, State as Look};

use crate::store::listing::{Listing, Source};

use super::super::bytes::as_str;
use super::super::metrics::metrics;

#[path = "card_icon.rs"]
mod card_icon;

/// Inset of a NONOS icon inside the tile, in logical pixels.
const ICON_INSET: u32 = 6;

/// The tile at `x`, centred down the card whose top is `y`.
pub(super) fn tile(fb: &mut PaintBuffer, l: &Listing, x: u32, y: u32) {
    let (m, s, r) = (metrics(), scale(), roles());
    let square = Rect { x, y: y + m.card_h.saturating_sub(m.tile) / 2, w: m.tile, h: m.tile };
    let icon = card_icon::of(&l.id);
    if l.known.logo.is_some() || icon.is_some() {
        draw::round(fb, square, s.px(CONTROL_RADIUS), r.inset);
    }
    if let Some(logo) = &l.known.logo {
        /* At the display scale, centred on the tile, as the market sized it. */
        let side = s.px(logo.side);
        let lx = (square.x + m.tile / 2).saturating_sub(side / 2);
        let ly = (square.y + m.tile / 2).saturating_sub(side / 2);
        return fb.blit_rgba8_scaled(lx, ly, side, side, &logo.rgba, logo.side, logo.side);
    }
    if let Some(icon) = icon {
        let inset = s.px(ICON_INSET);
        let side = m.tile.saturating_sub(inset * 2);
        return draw::icon(fb, icon, square.x + inset, square.y + inset, side, r.text);
    }
    let initial = [l.name.first().copied().unwrap_or(b'?').to_ascii_uppercase()];
    let own = Look { selected: l.source == Source::NonOs, ..Look::default() };
    let pill = Pill::new(as_str(&initial)).state(own);
    let w = pill.size().0;
    pill.draw(fb, Rect { x: x + m.tile.saturating_sub(w) / 2, y, w, h: m.card_h });
}
