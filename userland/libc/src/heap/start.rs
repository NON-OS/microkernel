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

//! A heap's first map, and the one it asks for when that is refused: each
//! refusal halves the start, down to LEAST, as the growth of a bound heap
//! halves its step (growth.rs), so a capsule started while memory is short
//! begins small and grows as blocks need it rather than end. Pure: the
//! host proofs mount it.

/// The smallest first map a heap asks for before it gives up.
pub const LEAST: usize = 1 << 20;

/// The start asked after `refused` was refused: half of it, not below
/// LEAST; None once LEAST or less was refused.
pub const fn after(refused: usize) -> Option<usize> {
    if refused <= LEAST {
        None
    } else if refused / 2 < LEAST {
        Some(LEAST)
    } else {
        Some(refused / 2)
    }
}

/// The first map of `floor` bytes by `map`, or of each start `after` gives
/// in turn while the one before is refused: what was mapped and its size.
pub fn first_map<T>(floor: usize, mut map: impl FnMut(usize) -> Option<T>) -> Option<(T, usize)> {
    let mut asked = floor;
    loop {
        if let Some(got) = map(asked) {
            return Some((got, asked));
        }
        asked = after(asked)?;
    }
}
