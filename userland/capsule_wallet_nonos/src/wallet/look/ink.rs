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

//! The colours of the design, and nothing else on its screens.

pub const GROUND: u32 = 0xFF00_0000;
pub const TEXT: u32 = 0xFFEE_EEEE;
/// Places not chosen, row names, hints.
pub const DIM: u32 = 0xFF94_9494;
/// The line under a title.
pub const SUB: u32 = 0xFF9C_9C9C;
/// Running text a person reads.
pub const SOFT: u32 = 0xFFC4_C4C4;
/// The unit beside a figure, a spent or absent value.
pub const UNIT: u32 = 0xFF8A_8A8A;
pub const BORDER: u32 = 0xFF5A_5A5A;
pub const SIDE_LINE: u32 = 0xFF26_2626;
pub const ROW_LINE: u32 = 0xFF24_2424;
pub const OFF: u32 = 0xFF33_3333;
pub const CYAN: u32 = 0xFF66_FFFF;
/// What stops a payment or asks for care.
pub const AMBER: u32 = 0xFFFF_B547;

// The wolf's characters, by their KIND (look/wolf_art.rs).
pub const WOLF: u32 = 0xFFCF_CFCF;
pub const PAPER: u32 = 0xFFFF_FFFF;
pub const SMOKE: u32 = 0xFF6A_6A6A;
