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

//! Where a window goes when the canvas changes under it: a display pulled out
//! or plugged in while the window is open. The compositor lays its canvas out
//! again and the window kept the place the old canvas gave it, so a window on
//! the display that went was drawn past the new edge, out of reach, and a
//! window full screen on the wider canvas ran off it.
//!
//! A window wholly on the new canvas stays where it is. One past its right or
//! bottom edge is made no larger than the work area (between the menubar and
//! the dock's band), by min_size.rs's rule, where the display wins, and
//! pulled back along each edge until all of it is on screen. A full-screen
//! window takes the full-screen rect of the new canvas, and the rect it goes
//! back to is brought on screen the same way, but for a display plugged in
//! beside it: with the displays extended the compositor lays the new one to
//! the right of the first and the canvas grows wider at the same height, and
//! a window filling the first display keeps filling it alone.

use super::chrome::{full_screen, work_area};
use super::min_size::settle_at;

pub type Rect = (u32, u32, u32, u32);

/// The rect for a window at `rect`, never smaller than `least`
/// (min_size.rs), on a `width` by `height` canvas with a band of `band`
/// logical pixels kept at its foot; None where it stays.
pub fn back_on(rect: Rect, least: (u32, u32), width: u32, height: u32, band: u32) -> Option<Rect> {
    let (x, y, w, h) = rect;
    if width == 0 || height == 0 {
        return None;
    }
    if x.saturating_add(w) <= width && y.saturating_add(h) <= height {
        return None;
    }
    let (_, top, area_w, area_h) = work_area(width, height, band);
    let (nw, nh) = settle_at((w, h), least, Some((area_w, area_h)));
    let nx = x.min(width.saturating_sub(nw));
    let ny = y.min((top + area_h).saturating_sub(nh));
    Some((nx, ny, nw, nh))
}

/// The same for a window shown full screen at `rect`: the full-screen rect of
/// the new canvas when it differs.
pub fn full_on(rect: Rect, width: u32, height: u32) -> Option<Rect> {
    if width == 0 || height == 0 {
        return None;
    }
    if rect.2 < width && rect == full_screen(rect.2, height) {
        return None;
    }
    let want = full_screen(width, height);
    (want != rect).then_some(want)
}

/// How often a window asks the compositor its canvas size, in milliseconds.
pub const LOOK_MS: i64 = 2000;

/// The canvas a window last saw, and when it last looked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seen {
    at_ms: i64,
    size: Option<(u32, u32)>,
}

impl Seen {
    /// Seen at `now`, the canvas not yet known.
    pub fn new(now: i64) -> Self {
        Seen { at_ms: now, size: None }
    }

    /// Whether to ask again at `now`; a clock that went back asks at once.
    pub fn due(&self, now: i64) -> bool {
        now < self.at_ms || now - self.at_ms >= LOOK_MS
    }

    /// The canvas answered `size` at `now`; whether it changed since the last
    /// answer. The first answer is no change: the window opened fitted to it.
    pub fn saw(&mut self, now: i64, size: (u32, u32)) -> bool {
        let was = self.size.replace(size);
        self.at_ms = now;
        was.is_some_and(|w| w != size)
    }

    /// Asked at `now` and not answered: asked again after the wait.
    pub fn unanswered(&mut self, now: i64) {
        self.at_ms = now;
    }
}
