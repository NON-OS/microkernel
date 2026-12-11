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

//! The size of one file, asked with the short budget of what the shell
//! asks on its own (`constants::TIMEOUT_MS`), and with "not there" kept
//! apart from a refusal and from no answer.

use alloc::vec;

use super::call::call_status;
use super::constants::{HDR_LEN, OP_STAT};
use super::owner_body::owner_body;

/// The answer of vfs for a path that is not there (ENOENT).
const NOT_FOUND: i32 = -2;
/// An answer too short to hold a size (EIO).
const SHORT: i32 = -5;

/// Ok(None) only when vfs said nothing is there; Ok(Some) with the bytes
/// and whether it is a directory; Err with the errno of vfs, or `NO_REPLY`.
pub fn size(path: &[u8]) -> Result<Option<(u64, bool)>, i32> {
    let mut rx = vec![0u8; HDR_LEN + 24];
    let total = match call_status(OP_STAT, &owner_body(path), &mut rx) {
        Ok(total) => total,
        Err(NOT_FOUND) => return Ok(None),
        Err(status) => return Err(status),
    };
    let body = rx.get(HDR_LEN + 4..total.min(rx.len())).ok_or(SHORT)?;
    let bytes: [u8; 8] = body.get(..8).and_then(|b| b.try_into().ok()).ok_or(SHORT)?;
    let flags: [u8; 4] = body.get(8..12).and_then(|b| b.try_into().ok()).ok_or(SHORT)?;
    Ok(Some((u64::from_le_bytes(bytes), u32::from_le_bytes(flags) & 1 != 0)))
}
