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

//! Scrolling the main area of the new frame, for a Text size that makes a
//! screen taller than the window. While a screen draws, every primitive of
//! look/ moves its drawing up by the scroll and the press table drops what
//! lies outside the band between the top margin and the row of buttons
//! (hits::band);
//! then the margins are cleared and the buttons drawn where they stay.

use core::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::widgets::Rect;

use super::ink::GROUND;

static ON: AtomicBool = AtomicBool::new(false);
static SHIFT: AtomicU32 = AtomicU32::new(0);
/// The band the content shows in, the main area's left and width, and the
/// lowest row the content reached, before the shift.
static TOP: AtomicU32 = AtomicU32::new(0);
static BOTTOM: AtomicU32 = AtomicU32::new(u32::MAX);
static LEFT: AtomicU32 = AtomicU32::new(0);
static WIDTH: AtomicU32 = AtomicU32::new(0);
static REACH: AtomicU32 = AtomicU32::new(0);
/// The first press the content put.
static FIRST: AtomicU32 = AtomicU32::new(0);

/// Start drawing the content of `main`, its band `band`, `shift` up. The
/// margins cleared start right of the column's line.
pub fn begin(shift: u32, main: Rect, band: Rect) {
    SHIFT.store(shift, Relaxed);
    TOP.store(band.y, Relaxed);
    BOTTOM.store(band.y + band.h, Relaxed);
    let line = nonos_toolkit::design::scale::scale().hair();
    LEFT.store(main.x + line, Relaxed);
    WIDTH.store(main.w.saturating_sub(line), Relaxed);
    REACH.store(0, Relaxed);
    ON.store(true, Relaxed);
    crate::wallet::screen::hits::band(Some((shift, band.y, band.y + band.h)));
    FIRST.store(crate::wallet::screen::hits::count() as u32, Relaxed);
}

/// The shift now; 0 outside a screen's content.
pub fn shift() -> u32 {
    if ON.load(Relaxed) {
        SHIFT.load(Relaxed)
    } else {
        0
    }
}

/// Note that the content reaches down to `bottom`, before the shift.
pub fn note(bottom: u32) {
    if ON.load(Relaxed) {
        REACH.fetch_max(bottom, Relaxed);
    }
}

/// `r` moved up by the shift and cut at the top of the window; None when
/// nothing of it is left.
pub fn moved(r: Rect) -> Option<Rect> {
    note(r.y.saturating_add(r.h));
    let s = shift();
    let bottom = r.y.saturating_add(r.h).checked_sub(s).filter(|b| *b > 0)?;
    let top = r.y.saturating_sub(s);
    Some(Rect::new(r.x, top, r.w, bottom - top))
}

/// End the content at `bottom`: clear what was drawn past the band, set
/// how far it can scroll, and draw unmoved from here on.
pub fn close(fb: &mut PaintBuffer, bottom: u32) {
    if !ON.swap(false, Relaxed) {
        return;
    }
    crate::wallet::screen::hits::band(None);
    crate::wallet::screen::hits::cut(FIRST.load(Relaxed) as usize, bottom);
    let (x, w, s) = (LEFT.load(Relaxed), WIDTH.load(Relaxed), SHIFT.load(Relaxed));
    let top = TOP.load(Relaxed);
    if s > 0 {
        fb.fill_rect(x, 0, w, top, GROUND);
    }
    fb.fill_rect(x, bottom, w, fb.height.saturating_sub(bottom), GROUND);
    let reach = REACH.load(Relaxed);
    crate::wallet::screen::hits::reach(reach.saturating_sub(s), s, bottom);
}

/// End a screen that drew no row of buttons, at the bottom of its band.
pub fn finish(fb: &mut PaintBuffer) {
    close(fb, BOTTOM.load(Relaxed));
}
