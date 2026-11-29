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

use crate::art::Art;
use crate::canvas::Canvas;
use crate::hero::Hero;
use crate::math::Rng;
use crate::motes::Mote;
use crate::{Cell, LAMPS, WINDOWS};

pub struct Renderer {
    pub cols: usize,
    pub rows: usize,
    pub(crate) art: Art,
    /// The frame's pixels, and the still backdrop (sky, towers, catwalk)
    /// it starts from, drawn again only when the camera or a window moves.
    pub(crate) canvas: Canvas,
    pub(crate) back: Canvas,
    pub(crate) back_key: Option<(i64, [u8; WINDOWS])>,
    /// Each window's centre in the towers' pixels, by number less one.
    pub(crate) rooms: Vec<(i16, i16)>,
    pub(crate) hero: Hero,
    pub(crate) level: [f32; WINDOWS + LAMPS],
    pub(crate) motes: Vec<Mote>,
    /// The dust the figure's feet kicked up.
    pub(crate) dust: Vec<crate::dust::Puff>,
    pub(crate) rng: Rng,
    /// The console's monitor face, a step for each surge of messages.
    pub(crate) face: usize,
    /// How far the signboard's lights have run, in frames.
    pub(crate) neon: f32,
    pub(crate) cells: Vec<Cell>,
    /// The command the jobs board's screen runs across it (`ticker`).
    pub(crate) board_text: Vec<u8>,
    /// Seconds since the world began.
    pub(crate) t: f32,
}
