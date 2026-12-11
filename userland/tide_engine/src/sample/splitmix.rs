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
//! The randomness of the sampler: a pure function of the seed and the position,
//! so a token can be drawn again, by a draft check or another machine.

/// The output of SplitMix64 for state `x`: the golden-ratio step, then its mix.
pub fn splitmix64(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// The draw for the token at absolute position `pos`, in [0, 1): 24 bits,
/// so the f32 holds it exactly.
pub fn draw(seed: u64, pos: u64) -> f32 {
    (splitmix64(seed ^ splitmix64(pos)) >> 40) as f32 / (1u32 << 24) as f32
}
