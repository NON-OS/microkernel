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

use super::{book, damage, guide, panel, shop, timing, World};

impl World {
    pub fn new(walked: bool) -> World {
        World {
            on: true,
            scene: None,
            drive: Drive::new(),
            inputs: Inputs::default(),
            sampled_ms: 0,
            shaded_ms: 0,
            cells: Vec::new(),
            lit: 0,
            held: 0,
            timing: timing::Timing::default(),
            door: None,
            panel: panel::Panel::default(),
            guide: guide::Guide::new(walked),
            book: book::Book::default(),
            shop: shop::Shop::default(),
            dmg: damage::Damage::default(),
        }
    }

    /// Fit the scene to a grid of `cols` by `rows` cells. Casting the scene
    /// costs a fraction of a second at a large size, so it happens only
    /// when the grid changes.
    pub fn fit(&mut self, cols: usize, rows: usize) {
        let same = self.scene.as_ref().is_some_and(|s| s.cols == cols && s.rows == rows);
        if !same && cols > 0 && rows > 0 {
            self.scene = Some(Renderer::new(cols, rows));
            self.cells.clear();
        }
    }
}
