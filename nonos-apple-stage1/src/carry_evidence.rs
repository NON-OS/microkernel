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

//! The boot evidence the stage carries after the kernel, for the check of
//! the stage the kernel makes: the v4 trailer that proves the measurement
//! of the stage is enrolled, then the boot-root record the device policy key
//! signs. Each is a block: a magic, its length (u64, little endian), its
//! bytes. A block starts eight-aligned after what comes before it, the
//! trailer block first; either may be absent. The object ends where the
//! last block ends.
//!
//! Nothing here trusts a block: it only finds it. The kernel decides.

use crate::carry::{CarryError, HEADER_LEN};

/// What starts the trailer block.
pub const TRAILER: [u8; 8] = *b"NONOSBTR";
/// What starts the boot-root record block.
pub const RECORD: [u8; 8] = *b"NONOSBRR";
/// The longest block, the longest module the kernel reads.
pub const MAX_BLOCK: u64 = 4 << 20;

/// Where each block lies, its bytes only, and where the last one ends.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Evidence {
    pub trailer: Option<(u64, u64)>,
    pub record: Option<(u64, u64)>,
    pub end: u64,
}

/// `at` rounded up to eight bytes.
pub fn pad(at: u64) -> Option<u64> {
    at.checked_add(7).map(|x| x & !7)
}

/// The blocks after `after`, the end of the kernel, below `top`; `header`
/// reads the 16 bytes at an eight-aligned address the caller has bounded.
pub fn find(
    after: u64,
    top: u64,
    header: impl Fn(u64) -> [u8; HEADER_LEN as usize],
) -> Result<Evidence, CarryError> {
    let mut e = Evidence { end: after, ..Evidence::default() };
    let mut next = pad(after).ok_or(CarryError::PastLoaded)?;
    for magic in [TRAILER, RECORD] {
        let Some((at, len)) = block(next, top, magic, MAX_BLOCK, &header)? else { continue };
        *(if magic == TRAILER { &mut e.trailer } else { &mut e.record }) = Some((at, len));
        e.end = at + len;
        next = pad(e.end).ok_or(CarryError::PastLoaded)?;
    }
    Ok(e)
}

/// The bytes of the block of `magic` at `next`, eight-aligned, of 1 to `max`
/// bytes and wholly below `top`; None when no such block starts there.
pub fn block(
    next: u64,
    top: u64,
    magic: [u8; 8],
    max: u64,
    header: impl Fn(u64) -> [u8; HEADER_LEN as usize],
) -> Result<Option<(u64, u64)>, CarryError> {
    let Some(at) = next.checked_add(HEADER_LEN).filter(|&at| at <= top) else { return Ok(None) };
    let h = header(next);
    if h[..8] != magic {
        return Ok(None);
    }
    let mut len = [0u8; 8];
    len.copy_from_slice(&h[8..]);
    let len = u64::from_le_bytes(len);
    if len == 0 || len > max {
        return Err(CarryError::BadLength);
    }
    at.checked_add(len).filter(|&end| end <= top).ok_or(CarryError::PastLoaded)?;
    Ok(Some((at, len)))
}
