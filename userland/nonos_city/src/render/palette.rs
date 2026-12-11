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
//! The colours of the city, ARGB: a night palette of its own. Slate streets on
//! stone slabs, earth parcels, warm lamps; cyan for what the kernel or a
//! seal vouches for, ember for what is refused or failing.

pub const ROAD: u32 = 0xFF2B_303C;
pub const LANE: u32 = 0xFF9A_9078;
pub const CURB: u32 = 0xFF4E_5260;
pub const STONE: u32 = 0xFF5A_5050;
pub const GROUND: u32 = 0xFF2C_3530;
pub const GROUND_ALT: u32 = 0xFF34_3A34;
pub const PLAZA: u32 = 0xFF5A_5468;
pub const PLAZA_ALT: u32 = 0xFF4C_4658;
pub const WATER: u32 = 0xFF1A_4868;
pub const WATER_DEEP: u32 = 0xFF0A_2440;
pub const WATER_GLINT: u32 = 0xFF9C_C4E8;
pub const LAMP: u32 = 0xFFFF_C27A;
pub const POLE: u32 = 0xFF1A_1C24;

pub const CRACK: u32 = 0xFF0C_0A0E;
pub const SMOKE: u32 = 0xFF8A_8088;
pub const SCAFFOLD: u32 = 0xFFD8_A452;

pub const KERNEL: u32 = 0xFF4F_D8E8;
pub const SPARK: u32 = 0xFFFF_F2B0;
pub const EMBER: u32 = 0xFFFF_5A36;
pub const SEALED: u32 = 0xFF5E_E0A0;
pub const HALL: u32 = 0xFFD8_D0C4;
pub const PLANT: u32 = 0xFF8A_8F9E;
pub const PLANT_GLOW: u32 = 0xFFFF_B347;
pub const HULL: u32 = 0xFF3A_3036;
pub const GOLD: u32 = 0xFFE8_C060;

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
