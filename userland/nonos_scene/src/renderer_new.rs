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

//! A renderer for a window of a given size.

use alloc::vec::Vec;

use crate::art::Art;
use crate::canvas::Canvas;
use crate::hero::Hero;
use crate::math::Rng;
use crate::street::START;
use crate::{Renderer, BLANK, LAMPS, WINDOWS};

impl Renderer {
    /// `rows` is the scene's height in cells, any status line kept outside.
    pub fn new(cols: usize, rows: usize) -> Renderer {
        let art = Art::load();
        let rooms = crate::windows::centres(&art.rooms);
        Renderer {
            cols,
            rows,
            art,
            canvas: Canvas::new(cols, rows * 2),
            back: Canvas::new(cols, rows * 2),
            back_key: None,
            rooms,
            hero: Hero::new(START),
            level: [0.0; WINDOWS + LAMPS],
            motes: Vec::new(),
            dust: Vec::new(),
            board_text: Vec::new(),
            rng: Rng::new(0x9e37_79b9),
            face: 0,
            neon: 0.0,
            cells: alloc::vec![BLANK; cols * rows],
            t: 0.0,
        }
    }

    /// The baked images that did not decode and are not drawn: empty when
    /// the build is sound.
    pub fn broken_art(&self) -> &[&'static str] {
        &self.art.broken
    }
}
