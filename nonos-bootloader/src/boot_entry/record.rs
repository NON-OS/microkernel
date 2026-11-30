// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The loader's record that it placed its entry: the option number and the
//! SHA-256 of the device path it boots, 34 bytes. The record answers for
//! that path alone, so the same loader installed to another disk places its
//! own entry once, while a person's later choice about this disk's entry
//! stands. Pure, so the host proofs mount this file as it is.

use sha2::{Digest, Sha256};

pub const RECORD_LEN: usize = 34;

/// The record of option `number` booting the loader at `own`.
pub fn record(number: u16, own: &[u8]) -> [u8; RECORD_LEN] {
    let mut out = [0u8; RECORD_LEN];
    out[..2].copy_from_slice(&number.to_le_bytes());
    out[2..].copy_from_slice(&Sha256::digest(own));
    out
}

/// Whether `stored`, a record as firmware returned it, was made for the
/// loader at `own`.
pub fn records_path(stored: &[u8], own: &[u8]) -> bool {
    stored.len() == RECORD_LEN && stored[2..] == Sha256::digest(own)[..]
}
