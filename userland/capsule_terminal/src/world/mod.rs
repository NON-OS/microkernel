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

//! The world: the terminal's front room, a lit isometric scene drawn in
//! character cells by `nonos_scene` and lit by the kernel's own counters.
//! Ctrl+` steps between the world and the shell either way, E at the
//! console steps in, E at the signboard reads the machine's numbers, E at
//! the lectern opens the almanac of commands, E at the stall the market,
//! and the shell is kept as it was behind the world. A first start opens
//! with a walkthrough (`guide`).

mod act;
mod book;
mod cells_paint;
mod counters;
mod damage;
mod door;
mod door_paint;
mod guide;
mod guide_card;
mod guide_paint;
mod guide_text;
mod handoff;
mod held;
mod keys;
mod new;
mod paint;
mod panel;
mod reading;
mod shop;
mod text;
mod tick;
mod timing;

use alloc::vec::Vec;

use nonos_scene::drive::Drive;
use nonos_scene::{Cell, Inputs, Renderer};

pub struct World {
    /// The world is in front; the shell's tabs are behind it.
    pub on: bool,
    scene: Option<Renderer>,
    drive: Drive,
    inputs: Inputs,
    /// When the counters were last read and the last frame shaded, in ms.
    sampled_ms: i64,
    shaded_ms: i64,
    /// What the window shows now; the same cells again ask no repaint.
    cells: Vec<Cell>,
    lit: usize,
    /// The walking keys held down, one bit each (held::UP and the rest).
    held: u8,
    timing: timing::Timing,
    door: Option<door::Door>,
    /// The signboard's panel, open or not, and its lines.
    panel: panel::Panel,
    guide: guide::Guide,
    book: book::Book,
    shop: shop::Shop,
    pub dmg: damage::Damage,
}
