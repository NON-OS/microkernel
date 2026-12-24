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
//! The looks the user picks from (City v2 brief, section 5), each drawn
//! from the same city: the neon megacity set in type (city_neon ASCII
//! look, the first shown), the neon megacity itself (its art bible), the
//! model city and the Blueprint schematic. D steps through them; the HUD
//! names the one shown.

use city_neon::iso::{FARTHEST, TILE};
use city_neon::Neon;
use nonos_city::render::blueprint;
use nonos_city::render::iso::Camera;
use nonos_city::world::layout::FIRST_DISTRICT;
use nonos_city::{City, Frame, Renderer};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    Ascii,
    Model,
    Neon,
    Blueprint,
}

impl Look {
    pub fn next(self) -> Look {
        match self {
            Look::Ascii => Look::Neon,
            Look::Neon => Look::Model,
            Look::Model => Look::Blueprint,
            Look::Blueprint => Look::Ascii,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Look::Ascii => "ASCII city",
            Look::Model => "Model city",
            Look::Neon => "Neon megacity",
            Look::Blueprint => "Blueprint",
        }
    }
}

/// Why a frame was refused: the window handed over fewer pixels than its size.
pub const TOO_FEW_PIXELS: &str = "the window's pixels are fewer than its size";
/// Why a neon look gave way to the Blueprint: its buffers would not fit.
pub const NO_ROOM: &str = "there is not enough memory for that look, so the Blueprint is shown";

/// What the neon looks hold for each pixel of their picture: its G-buffers,
/// its light and its bloom. Measured at 54 bytes (city_proofs low_heap.rs);
/// asked for with room to spare.
pub const NEON_BYTES_PER_PX: usize = 64;

/// The renderers behind the looks, each kept with what it caches, and how
/// far back the neon view stands: 0 is closest, each step halves the city.
pub struct Looks {
    pub model: Renderer,
    pub neon: Neon,
    pub out: u32,
    /// The art direction grade, and which direction it grades in and
    /// whether the decoration moves: the Neon look is graded at its own size.
    pub grade: super::grade::Grade,
    pub tone: (usize, bool),
}

/// The neon view first shown: the whole city, filling most of the screen.
pub const NEON_OUT: u32 = 1;

/// The scale of the neon picture: whole screen pixels to one of its pixels,
/// so its picture is at most 540 rows.
fn neon_scale(h: u32) -> usize {
    (h as usize).div_ceil(540).max(2)
}

impl Looks {
    /// One step closer to the city, or farther from it, within the neon
    /// renderer reach.
    pub fn zoom(&mut self, closer: bool) {
        self.out = if closer { self.out.saturating_sub(1) } else { (self.out + 1).min(FARTHEST) };
    }

    /// Draws `city` at `at` in `look` into the `w` by `h` pixels of `px`,
    /// rows `stride` apart, or says why it could not.
    pub fn draw(
        &mut self,
        look: Look,
        city: &City,
        (at, deco): (u64, u64),
        (px, stride): (&mut [u32], usize),
        (w, h): (u32, u32),
    ) -> Result<(), &'static str> {
        self.keep_only(look);
        if matches!(look, Look::Neon | Look::Ascii) {
            let k = neon_scale(h);
            let (w, h) = (w as usize, h as usize);
            /* The neon renderer takes its buffers whole and cannot be
             * refused one; a heap too short for them is found by asking
             * first, and the Blueprint, which takes almost nothing, drawn. */
            if !self.neon_fits(w / k, h / k) {
                let mut f = Frame::new(px, stride, w as u32, h as u32).ok_or(TOO_FEW_PIXELS)?;
                let cam = Camera::fit(city.next_block.max(FIRST_DISTRICT), w as i32, h as i32);
                blueprint::draw(city, at, &mut f, &cam);
                return Err(NO_ROOM);
            }
            // The first frame at a size takes the neon buffers. Its kept
            // towers and sea wait a frame, so the room they are given is
            // measured with the buffers held, not before them: given it while
            // the buffers were still to come, they took what the grade's copy
            // of the picture then could not have. The grade's trail is taken
            // after that copy, and only when the heap gives it, so it need
            // not wait; drawn uncached, the frame is the same picture.
            let room = self.neon.kept.room;
            if (self.neon.g.w, self.neon.g.h) != (w / k, h / k) {
                self.neon.kept.room = Some(0);
            }
            // Set in type, the city stands one step closer, so a tower is
            // tall enough in characters to read.
            let out = if look == Look::Ascii { self.out.saturating_sub(1) } else { self.out };
            self.neon.render_with(city, (at, deco), (TILE * 4, TILE * 4), out, w / k, h / k);
            self.neon.kept.room = room;
            let off = ((w - w / k * k) / 2, (h - h / k * k) / 2);
            if look == Look::Ascii {
                self.neon.present_ascii(px, stride, (w, h), off, k);
            } else {
                self.present_neon((px, stride), (w, h), off, k);
            }
            return Ok(());
        }
        let mut f = Frame::new(px, stride, w, h).ok_or(TOO_FEW_PIXELS)?;
        if look == Look::Model {
            self.model.render_with(city, at, deco, &mut f);
            return Ok(());
        }
        let cam = Camera::fit(city.next_block.max(FIRST_DISTRICT), w as i32, h as i32);
        blueprint::draw(city, at, &mut f, &cam);
        Ok(())
    }
}
