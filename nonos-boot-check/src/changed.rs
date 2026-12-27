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

//! A copy of a trailer with one byte of its proof changed: the path still
//! folds to the root, so what refuses it is the STARK verifier itself.

use alloc::vec::Vec;

use crate::statement::{proof_of, Slot};

/// The copy and the offset of the byte changed in it, or `None` for a
/// trailer without a proof to change.
pub fn one_byte(slot: Slot, trailer: &[u8]) -> Option<(Vec<u8>, usize)> {
    let proof = proof_of(slot, trailer)?;
    let start = proof.as_ptr() as usize - trailer.as_ptr() as usize;
    let at = start + proof.len() / 2;
    let mut copy = trailer.to_vec();
    copy[at] ^= 0x01;
    Some((copy, at))
}
