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

//! Sizes, in logical pixels at the desktop's base text size. Text grows with
//! the toolkit's text scale inside `text_ttf`, and on a display denser than
//! 1080p with the display's scale over that of 1080p here (`drawn`); the
//! boxes around it grow by both, so a larger setting or a denser display
//! keeps every row's proportions. At 1080p and below SimpleX draws one to
//! one: its half of a 1080p screen keeps every way to begin on two lines at
//! the largest text (look1).

use nonos_toolkit::design::scale::scale as display;
use nonos_toolkit::ttf::text_scale::{scale, ONE};

pub const LIST_W: u32 = 300;
pub const ROW_H: u32 = 62;
pub const HEADER_H: u32 = 54;
pub const COMPOSE_H: u32 = 46;
pub const PAD: u32 = 12;
pub const GAP: u32 = 8;
pub const RADIUS: u32 = 12;
pub const LINE: u32 = 20;
pub const SMALL_LINE: u32 = 16;

/// The first line of a card: what the screen is for.
const HEADLINE: f32 = 22.0;
pub const HEADLINE_LINE: u32 = 30;
const TITLE: f32 = 17.0;
const NAME: f32 = 15.0;
const BODY: f32 = 14.0;
const SMALL: f32 = 11.5;

/// The display scale of the 1080p class, in quarters (the desktop shell picks
/// it for a 1920 by 1080 panel).
pub const FULL_HD_QUARTERS: u32 = 5;

/// The scale SimpleX draws at on a display of `quarters`, in quarters: the
/// display's scale over that of the 1080p class, rounded, never under one to
/// one. 1080p draws one to one, 1440p at 1.25 and 4K at 1.5, so each half of
/// a denser screen has at least the room of the 1080p half, where every way to
/// begin keeps to two lines at the largest text.
pub fn drawn(quarters: u32) -> u32 {
    ((quarters * 4 + FULL_HD_QUARTERS / 2) / FULL_HD_QUARTERS).max(4)
}

/// The scale SimpleX draws at on this display, in quarters.
fn shown() -> u32 {
    drawn(display().quarters())
}

/// `px` logical text pixels at the scale drawn at.
fn font(px: f32) -> f32 {
    px * shown() as f32 / 4.0
}

/// The headline's text size.
pub fn headline_px() -> f32 {
    font(HEADLINE)
}

/// The title's text size.
pub fn title_px() -> f32 {
    font(TITLE)
}

/// A name's text size.
pub fn name_px() -> f32 {
    font(NAME)
}

/// The body's text size.
pub fn body_px() -> f32 {
    font(BODY)
}

/// The small text size.
pub fn small_px() -> f32 {
    font(SMALL)
}

#[derive(Clone, Copy)]
pub struct Metrics {
    factor: u32,
    quarters: u32,
}

impl Metrics {
    pub fn now() -> Self {
        Metrics { factor: scale(), quarters: shown() }
    }

    /// `v` base pixels at the current text scale and the scale drawn at.
    pub fn px(&self, v: u32) -> u32 {
        ((v * self.factor / ONE) * self.quarters + 2) / 4
    }

    /// The list's width in a window `width` wide: at most two fifths of it.
    pub fn list_w(&self, width: u32) -> u32 {
        self.px(LIST_W).min(width * 2 / 5)
    }
}
