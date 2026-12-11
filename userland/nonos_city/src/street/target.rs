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
//! What the street view draws into: the frame and a depth buffer of 1/z,
//! and the night air every pixel is seen through, thicker with distance.

use crate::render::frame::{mix, Frame};

/// 1/z is kept as this over z.
pub const IZ_ONE: i64 = 1 << 32;
/// The distance at which fog starts to show, in world units.
pub const FOG_FROM: i64 = 9_000;

pub struct Target<'f, 'a> {
    pub frame: &'f mut Frame<'a>,
    depth: &'f mut [u32],
    pub haze: u32,
}

impl<'f, 'a> Target<'f, 'a> {
    /// A target over `frame`, its depth buffer cleared to the far plane.
    /// `depth` must hold a word for every pixel of the frame.
    pub fn new(frame: &'f mut Frame<'a>, depth: &'f mut [u32], haze: u32) -> Target<'f, 'a> {
        let n = (frame.width() * frame.height()) as usize;
        depth[..n].fill(0);
        Target { frame, depth, haze }
    }

    pub fn width(&self) -> i32 {
        self.frame.width()
    }

    pub fn height(&self) -> i32 {
        self.frame.height()
    }

    /// Whether a point at `iz` is nearer than what (x, y) holds.
    pub fn nearer(&self, x: i32, y: i32, iz: i64) -> bool {
        self.depth[(y * self.frame.width() + x) as usize] < iz as u32
    }

    /// Writes `c` at (x, y), nearer at `iz`, seen through the fog there.
    pub fn put(&mut self, x: i32, y: i32, iz: i64, c: u32) {
        self.depth[(y * self.frame.width() + x) as usize] = iz as u32;
        let seen = self.fogged(c, iz);
        self.frame.put(x, y, seen);
    }

    /// `c` seen through the air `iz` away; near enough, the air is clear.
    pub fn fogged(&self, c: u32, iz: i64) -> u32 {
        let clear = (iz * FOG_FROM) >> 24;
        if clear >= 256 {
            c
        } else {
            mix(self.haze, c, clear as u32)
        }
    }

    /// Row `y` pixels and depths, `y` within the frame, for drawing a run
    /// of it at once.
    pub fn rows(&mut self, y: i32) -> (&mut [u32], &mut [u32]) {
        let w = self.frame.width() as usize;
        let at = y as usize * w;
        (self.frame.row_mut(y), &mut self.depth[at..at + w])
    }

    /// Paints row `y` with `c` as seen `iz` away, behind everything drawn
    /// after it.
    pub fn row(&mut self, y: i32, c: u32, iz: i64) {
        let seen = self.fogged(c, iz);
        self.frame.row_mut(y).fill(seen);
    }

    /// Adds light at (x, y), or takes it away, if nothing nearer than `iz`
    /// stands there: a glow shines on what is behind it, not through what
    /// is in front, and a shadow falls on the ground, not on who casts it.
    pub fn ink_at(&mut self, x: i32, y: i32, iz: i64, ink: Ink, alpha: u32) {
        let inside = x >= 0 && y >= 0 && x < self.width() && y < self.height();
        if inside && self.depth[(y * self.frame.width() + x) as usize] <= iz as u32 {
            match ink {
                Ink::Light(c) => self.frame.add_px(x, y, c, alpha),
                Ink::Shade => self.frame.blend(x, y, 0xFF00_0000, alpha),
            }
        }
    }
}

/// What a glow does to what lies behind it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ink {
    Light(u32),
    Shade,
}
