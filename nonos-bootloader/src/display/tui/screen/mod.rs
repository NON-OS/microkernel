// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The art screens: full-bleed scenes with the text straight on them. A
//! screen is laid out in units, the pixels of a 1080 line display, and drawn
//! at the step that keeps its text readable on the display at hand. Each
//! draws only what its model holds (model.rs, setup.rs).

pub mod load;
pub mod menu;
pub mod setup;

use super::canvas::{Canvas, Paint};
use super::face::{Face, Type, LOGO};

pub const PAPER: u32 = 0xFFF2_F3F7;
pub const WHITE: u32 = 0xFFFF_FFFF;
pub const CYAN: u32 = 0xFF66_FFFF;
/// Danger, a refusal, and what was not checked; nothing else.
pub const AMBER: u32 = 0xFFFF_B547;
pub const INK: u32 = 0xFF05_0608;

/// The smallest display the screens are drawn on; below it, and with no
/// display at all, the same screens are plain lines (text.rs).
pub const MIN_W: i32 = 800;
pub const MIN_H: i32 = 600;

/// Pixels per three units, smallest first: 2/3 at 720 lines, 1 at 1080, 4/3
/// at 1440, 2 at 2160, 4 at 4320.
const STEPS: [i32; 5] = [2, 3, 4, 6, 12];

/// How a person asked the screens to be drawn (display/look.rs).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Look {
    /// Text a step larger, where the display has the room.
    pub large: bool,
    /// No art, black ground, no text dimmed.
    pub contrast: bool,
}

/// The brand alone, before there is anything to choose.
pub fn opening(c: &mut Canvas<'_>, s: &Sheet) {
    s.logo(c);
}

/// A key and what it does.
pub type Key<'a> = (&'a [u8], &'a [u8]);

/// A display, and the step the screens are drawn at on it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Sheet {
    pub w: i32,
    pub h: i32,
    pub look: Look,
    step: i32,
}

impl Sheet {
    /// None when the display is too small for the art screens.
    pub fn new(w: i32, h: i32, look: Look) -> Option<Sheet> {
        if w < MIN_W || h < MIN_H {
            return None;
        }
        let holds = |n: i32, uw: i32, uh: i32| w * 3 >= uw * n && h * 3 >= uh * n;
        let at = STEPS.iter().rposition(|&n| holds(n, 1200, 900)).unwrap_or(0);
        let up = STEPS.get(at + 1).filter(|&&n| look.large && holds(n, 1200, 720));
        Some(Sheet { w, h, look, step: *up.unwrap_or(&STEPS[at]) })
    }

    /// `u` units in pixels, rounded.
    pub fn px(&self, u: i32) -> i32 {
        (u * self.step * 2 + 3).div_euclid(6)
    }

    /// The whole units in `px` pixels.
    fn units_of(&self, px: i32) -> i32 {
        px * 3 / self.step
    }

    /// The display in units.
    fn units(&self) -> (i32, i32) {
        (self.w * 3 / self.step, self.h * 3 / self.step)
    }

    /// The left and right margin.
    fn margin(&self) -> i32 {
        self.px((self.units().0 * 6 / 100).min(112))
    }

    fn face(&self, face: Face, u: i32, track: i32) -> Type {
        Type { face, size64: u * self.step * 64 / 3, track }
    }

    /// `rgb` at `thousandths`, whole under high contrast.
    fn paint(&self, rgb: u32, thousandths: u32) -> Paint {
        Paint { rgb, a: if self.look.contrast { 255 } else { (thousandths * 255 + 500) / 1000 } }
    }

    /// The top of the keys at the foot; every screen ends above it.
    fn foot_top(&self) -> i32 {
        self.h - self.px((self.units().1 * 56 / 1000).min(60)) - self.px(26)
    }

    /// The foot of the logo; every screen starts under it.
    fn logo_foot(&self) -> i32 {
        self.logo_top() + self.px(44)
    }

    fn logo_top(&self) -> i32 {
        self.px((self.units().1 * 67 / 1000).min(72))
    }

    fn logo(&self, c: &mut Canvas<'_>) {
        let t = self.face(Face::Logo, 44, 0);
        for i in 0..LOGO.len() {
            t.draw(c, self.margin(), self.logo_foot(), &LOGO[i..=i], self.paint(WHITE, 1000));
        }
    }

    /// The keys that work here at the left, and one line at the right, its
    /// `strong` end brighter. The right line goes when there is no room.
    fn foot(&self, c: &mut Canvas<'_>, keys: &[Key<'_>], right: &[u8], strong: &[u8]) {
        self.foot_in(c, keys, right, strong, self.paint(PAPER, 700));
    }

    /// The same, the right line in `ink`.
    fn foot_in(
        &self,
        c: &mut Canvas<'_>,
        keys: &[Key<'_>],
        right: &[u8],
        strong: &[u8],
        ink: Paint,
    ) {
        let (key, text) = (self.face(Face::Strong, 20, 0), self.face(Face::Text, 20, 0));
        let base = text.baseline(self.foot_top(), self.px(26));
        let (bright, dim) = (self.paint(PAPER, 1000), self.paint(PAPER, 700));
        let mut x = self.margin();
        for (k, does) in keys {
            x += key.draw(c, x, base, k, bright) + self.px(10);
            x += text.draw(c, x, base, does, dim) + self.px(44);
        }
        let sw = text.width(strong);
        let at = self.w - self.margin() - text.width(right) - sw;
        if at >= x {
            text.draw(c, at, base, right, ink);
            text.draw(c, self.w - self.margin() - sw, base, strong, bright);
        }
    }
}
