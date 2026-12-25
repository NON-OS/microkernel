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

//! The focus ring, in an ink that shows on the body it is drawn round.

use crate::decorations::Rect;
use crate::theme::contrast::{at_least, LARGE};
use crate::theme::derive::mix;
use crate::theme::{roles, Opaque};
use crate::widgets::surface::Surface;

/*
 * The theme's ring holds 3:1 over every ground a control sits on, but a ring
 * is drawn on the control's own edge, and a control filled in the accent or a
 * status colour can be the ring's own colour. Over such a fill the ring is
 * drawn instead in the first ink that holds 3:1 against it: the ink made for
 * the accent, the text, the ground, then white or black, one of which holds
 * against any colour.
 */
/// Blends the focus ring round `at`, `width` thick with corner `radius`.
/// `fill` is the opaque body the ring lies on, or None when the control
/// draws no body of its own and the ring lies on the ground; `hovered`, that
/// the hover wash lies over the body too.
pub fn focus(
    fb: &mut impl Surface,
    at: Rect,
    radius: u32,
    width: u32,
    fill: Option<Opaque>,
    hovered: bool,
) {
    let r = roles();
    let (ring, wash) = (r.focus_ring.argb(), r.hover_wash.argb());
    let over = |f: u32, c: u32| mix(f, c, (c >> 24) as u8);
    let shows = |f: u32| at_least(over(f, ring), f, LARGE + 1);
    let under = |f: u32| if hovered { over(f, wash) } else { f };
    let c = match fill.map(|f| under(f.argb())) {
        Some(f) if !shows(f) => {
            let inks = [r.on_accent.argb(), r.text.argb(), r.bg.argb(), 0xFFFF_FFFF, 0xFF00_0000];
            inks.into_iter().find(|&i| at_least(i, f, LARGE + 1)).unwrap_or(0xFF00_0000)
        }
        _ => ring,
    };
    Surface::stroke_round(fb, at.x, at.y, at.w, at.h, radius, width, c);
}
