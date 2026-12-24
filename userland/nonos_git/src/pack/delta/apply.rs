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
//! The instruction loop.

extern crate alloc;

use alloc::vec::Vec;

use super::super::error::PackError;

/// Ceiling on what one delta may reconstruct, matching what inflate allows.
const MAX_TARGET: u64 = 256 * 1024 * 1024;
use super::copy::copy;
use super::size::{header_size, take};

/// Every offset and length is bounds checked against the base and the stated
/// target, so a malformed delta is refused rather than read past either.
pub fn apply(base: &[u8], delta: &[u8]) -> Result<Vec<u8>, PackError> {
    let mut at = 0usize;
    let base_len = header_size(delta, &mut at)?;
    let target_len = header_size(delta, &mut at)?;
    if base_len as usize != base.len() {
        return Err(PackError::BadDelta);
    }

    // The target size is the delta.s own claim, so it is checked before it is
    // believed and never used to reserve. A delta asserting a four gigabyte
    // result would otherwise allocate that much before a byte is copied.
    if target_len > MAX_TARGET {
        return Err(PackError::BadDelta);
    }
    let target = target_len as usize;
    let mut out = Vec::new();
    while at < delta.len() {
        let op = take(delta, &mut at)?;
        // What the target has left. Every instruction is held to it, so a
        // short delta of repeated copies cannot grow the output past its
        // stated size before the size is compared.
        let room = target - out.len();
        if op & 0x80 != 0 {
            copy(base, delta, &mut at, op, room, &mut out)?;
        } else {
            let len = usize::from(op & 0x7F);
            if len == 0 || len > room || at + len > delta.len() {
                return Err(PackError::BadDelta);
            }
            out.extend_from_slice(&delta[at..at + len]);
            at += len;
        }
    }

    if out.len() as u64 != target_len {
        return Err(PackError::BadDelta);
    }
    Ok(out)
}
