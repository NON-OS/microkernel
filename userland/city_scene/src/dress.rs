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
//! What each agent wears: its jacket in its own colour over darker
//! trousers of the same, and hair of its own, or for a builder a hard hat.
//! The worker art opens its palette with these six, in this order.

use nonos_city::render::frame::mix;

/// Jacket and its shade, trousers and their shade, hair and its shade.
pub type Dress = [u32; 6];

const HAIR: [(u32, u32); 5] = [
    (0xFF3A_2A22, 0xFF22_1814),
    (0xFF8A_5A32, 0xFF5A_3A22),
    (0xFFE0_B860, 0xFFA8_8034),
    (0xFFC0_4A2A, 0xFF7A_2A1A),
    (0xFFB8_B8C4, 0xFF78_7884),
];
const HAT: (u32, u32) = (0xFFF6_C23A, 0xFFB0_8418);
const NAVY: u32 = 0xFF1A_1C30;

pub fn dress(colour: u32, seed: u32, builder: bool) -> Dress {
    let (hair, shade) = if builder { HAT } else { HAIR[seed as usize % HAIR.len()] };
    let trousers = mix(colour, NAVY, 190);
    [colour, mix(colour, 0xFF00_0000, 80), trousers, mix(trousers, 0xFF00_0000, 90), hair, shade]
}
