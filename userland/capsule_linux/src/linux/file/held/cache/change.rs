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

//! `put` and `set_len` on a held copy: zero-filled gaps, MAX_FILE as the limit, ENOSPC past
//! the quota, and ENOMEM rather than an abort when the heap cannot grow.

/*
 * Writing into a copy, and cutting or growing it, as no shared map sees
 * it; what the maps see is seen.rs.
 */

use crate::linux::abi::errno;

use super::super::super::space::copies_allow;
use super::names::bytes as held_bytes;
use super::table::{now, size, with, MAX_FILE};
use super::too_large::too_large;

/*
 * Whether `path` copy may become `len` bytes: ENOSPC once the copies
 * together would pass the private directories' quota (`copies_allow`).
 */
fn room(path: &[u8], len: usize) -> Result<(), i64> {
    copies_allow(held_bytes(), size(path).unwrap_or(0), len as u64)
}

/* Write `bytes` at `at`, filling any gap with zeros, as a sparse write reads. */
pub fn put(path: &[u8], at: u64, bytes: &[u8]) -> Result<usize, i64> {
    let end = (at as usize).checked_add(bytes.len()).filter(|e| *e <= MAX_FILE);
    let end = end.ok_or_else(too_large)?;
    room(path, end.max(size(path).unwrap_or(0) as usize))?;
    with(path, |e| {
        grow(&mut e.data, end)?;
        e.data[at as usize..end].copy_from_slice(bytes);
        e.dirty = true;
        e.mtime_ms = now();
        Ok::<usize, i64>(bytes.len())
    })
    .ok_or(errno::EBADF)??;
    crate::linux::keep::wrote(path, at, bytes.len());
    Ok(bytes.len())
}

pub fn set_len(path: &[u8], len: u64) -> Result<(), i64> {
    let len = usize::try_from(len).ok().filter(|l| *l <= MAX_FILE).ok_or_else(too_large)?;
    room(path, len)?;
    with(path, |e| {
        grow(&mut e.data, len)?;
        e.data.truncate(len);
        e.dirty = true;
        e.mtime_ms = now();
        Ok::<(), i64>(())
    })
    .ok_or(errno::EBADF)??;
    crate::linux::keep::sized(path, len as u64);
    Ok(())
}

/*
 * A copy grown to `len` bytes, zeros after its end: ENOMEM, not an abort,
 * when the heap of this capsule cannot hold it (the cache of a wallet on a machine
 * with no memory to spare for the large heap, heap.rs).
 */
fn grow(data: &mut alloc::vec::Vec<u8>, len: usize) -> Result<(), i64> {
    let more = len.saturating_sub(data.len());
    data.try_reserve(more).map_err(|_| errno::ENOMEM)?;
    data.resize(len.max(data.len()), 0);
    Ok(())
}
