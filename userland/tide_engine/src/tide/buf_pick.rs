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
//! The buffer a read goes into, from the free ones of a reader: the smallest
//! that already holds the span, else the largest made big enough. The span
//! a unit reads is as large as a layer (half a gigabyte on a 70B model), so
//! a small free buffer is never grown while a large one sits idle, and the
//! old bytes of the one grown are let go before the new are taken, never
//! both at once. Growing asks the allocator and does not abort: a heap with
//! no room for the span is a read that fails, `IoError::Memory`.

use super::{IoError, SpanBuf};
use alloc::vec::Vec;

/// A buffer of at least `len` bytes, its first `len` zero or old bytes,
/// taken out of `free`.
pub(super) fn pick(free: &mut Vec<SpanBuf>, len: usize) -> Result<SpanBuf, IoError> {
    let fits = (0..free.len())
        .filter(|&i| free[i].bytes.len() >= len)
        .min_by_key(|&i| free[i].bytes.len());
    if let Some(i) = fits {
        return Ok(free.swap_remove(i));
    }
    let largest = (0..free.len()).max_by_key(|&i| free[i].bytes.capacity());
    let mut buf = largest.map_or_else(SpanBuf::new, |i| free.swap_remove(i));
    if buf.bytes.capacity() < len {
        // The old allocation goes before the new is asked for.
        buf.bytes = Vec::new();
        buf.bytes.try_reserve_exact(len).map_err(|_| IoError::Memory)?;
    }
    buf.bytes.resize(len, 0);
    Ok(buf)
}
