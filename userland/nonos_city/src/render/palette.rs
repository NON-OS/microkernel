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
//! The colours of the city, ARGB. A night palette of its own: slate ground,
//! warm lit windows, cyan for anything the kernel or a seal vouches for,
//! ember for anything refused or failing.

pub const SKY_TOP: u32 = 0xFF0B_1020;
pub const SKY_LOW: u32 = 0xFF1C_2440;
pub const GROUND: u32 = 0xFF2A_3140;
pub const ROAD: u32 = 0xFF3A_4152;
pub const WATER: u32 = 0xFF12_3A5C;
pub const WATER_GLINT: u32 = 0xFF2E_6A94;
pub const PLAZA: u32 = 0xFF4A_4458;

/// The three faces of a building, before any light.
pub const WALL_TOP: u32 = 0xFF6E_7A90;
pub const WALL_LEFT: u32 = 0xFF4C_566A;
pub const WALL_RIGHT: u32 = 0xFF3A_4254;
pub const WINDOW_DARK: u32 = 0xFF26_2C38;
pub const WINDOW_LIT: u32 = 0xFFFF_D27A;
pub const CRACK: u32 = 0xFF14_1418;
pub const SMOKE: u32 = 0xFF70_6A70;
pub const SCAFFOLD: u32 = 0xFFC8_9A4A;

pub const KERNEL: u32 = 0xFF4F_D8E8;
pub const SPARK: u32 = 0xFFFF_F2B0;
pub const EMBER: u32 = 0xFFFF_5A36;
pub const SEALED: u32 = 0xFF5E_E0A0;
pub const HALL: u32 = 0xFFB8_A8E0;
pub const PLANT: u32 = 0xFF8A_8F9E;
pub const PLANT_GLOW: u32 = 0xFFFF_B347;
pub const HULL: u32 = 0xFF5A_4636;

/// Agent colours, by id: distinct hues a worker keeps for the whole run.
pub const AGENTS: [u32; 8] = [
    0xFFFF_7A9C,
    0xFF7A_D7FF,
    0xFFB6_FF7A,
    0xFFFF_C46A,
    0xFFC9_8BFF,
    0xFF6A_FFD2,
    0xFFFF_8E5A,
    0xFFE6_E6F0,
];

pub fn agent(id: u16) -> u32 {
    AGENTS[id as usize % AGENTS.len()]
}
