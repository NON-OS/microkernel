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
//! The ring round the element of the page that the keyboard is on.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::theme::roles;

use crate::browser::layout::boxmodel::device_px;
use crate::browser::omnibox::Focus;
use crate::browser::state::State;
use crate::browser::ui::focus_ring_geom::{frame_bars, ring_box};

/* Where the keyboard is on the page: a ring round the element Tab reached,
 * two pixels of the accent inside one of white, so it shows on a light
 * page and a dark one alike. Drawn over the page, never in its layout, so
 * reaching an element moves nothing. */
pub(super) fn paint(state: &State, fb: &mut PaintBuffer) {
    let Some(r) = ring(state) else { return };
    let s = scale();
    let (band, edge) = (s.px(2) as i32, s.hair() as i32);
    outline(fb, r, edge, 0xFFFF_FFFF);
    let inner = [r[0] + edge, r[1] + edge, r[2] - 2 * edge, r[3] - 2 * edge];
    outline(fb, inner, band, roles().accent.argb());
}

/* The ring's outer box on screen, while the page has the keyboard on an
 * element that was laid out. */
pub(super) fn ring(state: &State) -> Option<[i32; 4]> {
    if state.ui.kbd != Focus::Page {
        return None;
    }
    let b = state.page_dom.as_ref()?.focus_box(state.focus?)?.map(device_px);
    Some(ring_box(b, state.scroll.min(i32::MAX as u32) as i32))
}

/* A frame `t` thick just inside the box `r`, clipped to the buffer. */
fn outline(fb: &mut PaintBuffer, r: [i32; 4], t: i32, argb: u32) {
    for [x, y, w, h] in frame_bars(r, t, fb.width, fb.height) {
        fb.fill_rect(x, y, w, h, argb);
    }
}
