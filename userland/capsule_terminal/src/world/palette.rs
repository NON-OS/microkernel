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
//! The world's own colours, which no theme reaches: the ground it is drawn on,
//! a board's face and title band, the band behind a picked row, and the inks
//! its words take. Every ink is held at the body-text floor, with a tenth to
//! spare, on every ground a word is drawn on.

/// The room's ground, and the guide's band from its top colour down to it.
pub const INK: u32 = 0xff0a_0b0d;
pub const GUIDE_TOP: u32 = 0xff0f_1a20;
/// A board's face, the top of its title band, and the band behind a picked row.
pub const FACE: u32 = 0xff0a_0d12;
pub const HEAD: u32 = 0xff10_1d23;
pub const BAND: u32 = 0xff13_2c30;

/// The brand's cyan, the paper words are printed in, and the quieter lines.
pub const CYAN: u32 = 0xff66_ffff;
pub const PAPER: u32 = 0xffe2_e8ef;
pub const DIM: u32 = 0xff8e_9196;
/// The shop's voice, and how a job or an install stands.
pub const AMBER: u32 = 0xffe5_a04b;
pub const GREEN: u32 = 0xff35_d07a;
pub const GOLD: u32 = 0xffe5_c07b;
pub const RED: u32 = 0xffee_6469;
