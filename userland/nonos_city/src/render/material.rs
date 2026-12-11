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
//! What a district is built of. Each district takes one material for all
//! its buildings, so neighbourhoods read apart at a glance: limestone,
//! blue glass, terracotta, graphite, teal glass, sandstone.

use super::building::scramble;
use super::frame::mix;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Material {
    pub wall: u32,
    pub roof: u32,
    /// Unlit glass, and the colour it takes toward the top floors as it
    /// catches the sky.
    pub glass: u32,
    pub sheen: u32,
}

pub const MATERIALS: [Material; 6] = [
    Material { wall: 0xFFB4_AA98, roof: 0xFF8C_8478, glass: 0xFF1E_2436, sheen: 0xFF3A_4666 },
    Material { wall: 0xFF52_7099, roof: 0xFF3A_4C68, glass: 0xFF16_2238, sheen: 0xFF41_6290 },
    Material { wall: 0xFFA0_5E4A, roof: 0xFF70_463A, glass: 0xFF22_1C26, sheen: 0xFF4A_3A48 },
    Material { wall: 0xFF62_6876, roof: 0xFF48_4D58, glass: 0xFF14_1820, sheen: 0xFF34_3E52 },
    Material { wall: 0xFF40_8288, roof: 0xFF2E_5C62, glass: 0xFF12_2628, sheen: 0xFF2E_5E66 },
    Material { wall: 0xFFC6_A676, roof: 0xFF9E_845E, glass: 0xFF26_2018, sheen: 0xFF4E_4636 },
];

/// Warm and cool light behind a lit window: homes and offices.
pub const LIT: [u32; 4] = [0xFFFF_D68A, 0xFFFF_C46A, 0xFFFF_E2A8, 0xFFCF_E6FF];

pub fn of_block(block: u32) -> Material {
    MATERIALS[(scramble(block, 3, 1) % MATERIALS.len() as u32) as usize]
}

/// The night air far blocks are seen through.
pub const HAZE: u32 = 0xFF2C_2A4A;

/// `m` seen through `k` of 256 of haze.
pub fn hazed(m: Material, k: u32) -> Material {
    Material {
        wall: mix(m.wall, HAZE, k),
        roof: mix(m.roof, HAZE, k),
        glass: mix(m.glass, HAZE, k / 2),
        sheen: mix(m.sheen, HAZE, k / 2),
    }
}
