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
//! Which buildings the view can see, in the order they are drawn, and
//! What a frame sees of the city: the ground tiles in view and the chunks in
//! sight of the towers. Both follow from the view, the frame size and the
//! chunks alone, so they are kept and worked out again only when one of
//! those changes, not every frame.

use alloc::vec::Vec;

use super::building::{FLOOR, MOST};
use super::chunks::{Chunks, Key};
use super::iso::View;
use super::towers::in_sight;

#[derive(Default)]
pub struct Sight {
    seen: Option<(View, usize, usize, (usize, u32))>,
    /// The ground tiles in view, in the order `View::tiles` gives them.
    pub tiles: Vec<(i64, i64)>,
    /// The chunks in sight of the towers (towers.rs in_sight).
    pub near: Vec<Key>,
}

impl Sight {
    /// Keep the sight of `view` over a `w` by `h` frame up to date.
    pub fn update(&mut self, view: &View, (w, h): (usize, usize), chunks: &Chunks) {
        let now = (*view, w, h, chunks.built());
        if self.seen == Some(now) {
            return;
        }
        let (wi, hi) = (w as i64, h as i64);
        self.tiles.clear();
        self.tiles.extend(view.tiles(wi, hi, 0).filter(|&(x, y)| chunks.ground(x, y)));
        self.near = in_sight(view, (wi, hi), MOST * FLOOR);
        self.seen = Some(now);
    }
}
