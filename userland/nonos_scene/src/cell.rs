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

/// Groups of the towers' windows, and the street lights' ways (in, out).
pub const WINDOWS: usize = 6;
pub const LAMPS: usize = 2;

/// One character cell as the terminal will show it: two square pixels of
/// the picture, the upper and the lower, and over them a glyph in its own
/// colour (a space for none).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Cell {
    pub ch: u8,
    pub rgb: [u8; 3],
    pub bold: bool,
    pub px: [[u8; 3]; 2],
}

pub const BLANK: Cell = Cell { ch: b' ', rgb: [0, 0, 0], bold: false, px: [[0; 3]; 2] };

impl Cell {
    /// A glyph over the pixels already there.
    pub fn text(self, ch: u8, rgb: [u8; 3], bold: bool) -> Cell {
        Cell { ch, rgb, bold, ..self }
    }
}

/// What drives the scene this frame. Levels are 0.0 to 1.0.
#[derive(Clone, Copy, Default)]
pub struct Inputs {
    pub windows: [f32; WINDOWS],
    pub lamps: [f32; LAMPS],
    /// Particles to release this frame, each travelling between two lit
    /// windows and coming to rest there.
    pub release: u32,
    /// How busy the processors are, 0.0 to 1.0, smoothed over seconds.
    pub cpu: f32,
    /// The jobs running in the console's tab, which work the jobs board.
    pub jobs: u8,
    /// The apps open on the machine, which light the hotel's sign.
    pub apps: u8,
    /// The anonymity network, for the antenna's beacon: 0 its client not
    /// running, 1 up with no gateway, 2 linked.
    pub net: u8,
}
