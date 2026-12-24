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
//! A whole frame of the neon city: the ground, the harbour, the sea, every building
//! and figure in sight drawn into the buffers, then the wet streets, the
//! bloom and the light pass.

use alloc::vec::Vec;
use nonos_city::{world::layout::block_origin, City};

use super::chunks::Chunks;
use super::gbuf::Gbuf;
use super::iso::TILE;

pub struct Neon {
    pub g: Gbuf,
    pub chunks: Chunks,
    /// The lit picture, 0xFFRRGGBB.
    pub out: Vec<u32>,
    /// Whether the picture softens toward its top and bottom.
    pub focus: bool,
    /// What `out` was lit from, so only what changed is lit again (relight.rs).
    pub lit: super::relight::Relight,
    /// The names and the agents the last frame showed, where it put them,
    /// for the ASCII look to set over the type (marks.rs).
    pub names: Vec<super::marks::Mark>,
    pub agents: Vec<super::marks::Agent>,
    /// The finished towers, kept drawn (tower_kept.rs), and the still
    /// scene they stand in (still.rs).
    pub kept: super::tower_kept::Kept,
    pub still: super::still::Still,
    /// The ground tiles and chunks in view, kept while the view stands (sight.rs).
    pub sight: super::sight::Sight,
    /// Each cell's character in the ASCII look, kept while its pixels stay
    /// (ascii_cells.rs).
    pub cells: super::ascii_cells::Cells,
}

/// Where building `id` stands: its plot middle, in units.
pub fn plot(city: &City, id: usize) -> (i64, i64) {
    let b = &city.buildings[id];
    let (bx, by) = block_origin(city.districts[b.district].block);
    ((bx + b.tile.0) as i64 * TILE + TILE / 2, (by + b.tile.1) as i64 * TILE + TILE / 2)
}

impl Neon {
    pub fn new() -> Neon {
        Neon {
            g: Gbuf::new(1, 1),
            chunks: Chunks::default(),
            out: Vec::new(),
            focus: true,
            lit: super::relight::Relight::default(),
            names: Vec::new(),
            agents: Vec::new(),
            kept: super::tower_kept::Kept::default(),
            still: super::still::Still::default(),
            sight: super::sight::Sight::default(),
            cells: super::ascii_cells::Cells::default(),
        }
    }

    /// Draws `city` at `now` into a `w` by `h` picture with world point
    /// `centre` in its middle, the view `out` halves back. Decoration moves
    /// with `now` too, as a replay draws it.
    pub fn render(
        &mut self,
        city: &City,
        now: u64,
        centre: (i64, i64),
        out: u32,
        w: usize,
        h: usize,
    ) {
        self.render_with(city, (now, now), centre, out, w, h);
    }
}

impl Default for Neon {
    fn default() -> Neon {
        Neon::new()
    }
}
