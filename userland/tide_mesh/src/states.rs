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

//! The hidden states of a pass crossing the pair, for a model split by
//! layers between the two machines (`tide_engine`, `engine/split.rs`).
//! Each value crosses as its four bytes, so the second machine goes on
//! from the very bits the first one made.

use alloc::vec::Vec;

use crate::carry::{parts, Gather};
use crate::pair::Pair;
use crate::MeshError;

/// A part of the states of one pass, and the last part.
pub const STATES: u8 = 0x20;
pub const STATES_END: u8 = 0x21;

/// The frames that carry the states `h` to the peer.
pub fn send_states(pair: &mut Pair, h: &[f32]) -> Result<Vec<Vec<u8>>, MeshError> {
    let bytes: Vec<u8> = h.iter().flat_map(|x| x.to_bits().to_le_bytes()).collect();
    parts(pair, (STATES, STATES_END), &bytes)
}

/// What gathers the frames of `send_states`; `states` reads what it gives.
pub fn gather_states() -> Gather {
    Gather::of((STATES, STATES_END))
}

/// The states a gathered run of frames holds.
pub fn states(bytes: &[u8]) -> Result<Vec<f32>, MeshError> {
    let (whole, rest) = bytes.as_chunks::<4>();
    match rest.is_empty() {
        true => Ok(whole.iter().map(|b| f32::from_bits(u32::from_le_bytes(*b))).collect()),
        false => Err(MeshError::Damaged),
    }
}
