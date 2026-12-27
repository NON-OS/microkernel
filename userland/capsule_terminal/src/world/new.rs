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

use alloc::vec::Vec;

use nonos_scene::drive::Drive;
use nonos_scene::{Inputs, Renderer};

use super::{book, damage, guide, panel, rooms, shop, taps, timing, work, World};

impl World {
    /// A world whose walkthrough was `walked` before, in front unless the
    /// window was last left in the shell (`shell`), graded in glacier unless
    /// the user chose the colours of the street (`plain`).
    pub fn new(walked: bool, shell: bool, plain: bool) -> World {
        World {
            on: !shell,
            scene: None,
            drive: Drive::new(),
            inputs: Inputs::default(),
            sampled_ms: 0,
            shaded_ms: 0,
            cells: Vec::new(),
            lit: 0,
            held: taps::Held::default(),
            timing: timing::Timing::default(),
            door: None,
            panel: panel::Panel::default(),
            guide: guide::Guide::new(walked),
            book: book::Book::default(),
            shop: shop::Shop::default(),
            rooms: rooms::Rooms::default(),
            work: work::Work::default(),
            dmg: damage::Damage::default(),
            grade: super::look::grade(plain),
            focused: true,
        }
    }

    /// Fit the scene to a grid of `cols` by `rows` cells, made again only
    /// when the grid changes. Art that did not decode is logged, once.
    pub fn fit(&mut self, cols: usize, rows: usize) {
        let same = self.scene.as_ref().is_some_and(|s| s.cols == cols && s.rows == rows);
        if !same && cols > 0 && rows > 0 {
            let scene = Renderer::new(cols, rows);
            super::log::broken(scene.broken_art());
            super::work::note::refit(cols, rows);
            self.scene = Some(scene);
            self.cells.clear();
        }
    }
}
