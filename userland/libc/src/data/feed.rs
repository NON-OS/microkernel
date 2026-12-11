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

//! Feeding a stream into the data volume, and taking an import off it.

use crate::syscall::{call_raw, N_MK_DATA_FEED, N_MK_DATA_FEED_BEGIN, N_MK_DATA_REMOVE};

/// Begin feeding `name`, `bytes` long with SHA-256 `sha256`, or take up its
/// stream where it stopped; `probe` only says where it would start. Needs
/// StreamImport. The byte to feed from; EALREADY once imported and verified.
pub fn mk_data_feed_begin(name: &[u8], sha256: &[u8; 32], bytes: u64, probe: bool) -> i64 {
    let (p, n) = (name.as_ptr() as u64, name.len() as u64);
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_MK_DATA_FEED_BEGIN, [p, n, sha256.as_ptr() as u64, bytes, probe as u64, 0]) }
}

/// Seal `chunk`, at most 1 MiB, after what the stream of the caller holds; how far it has come.
pub fn mk_data_feed(chunk: &[u8]) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_MK_DATA_FEED, [chunk.as_ptr() as u64, chunk.len() as u64, 0, 0, 0, 0]) }
}

/// End the stream of the caller: `keep` puts it down, mark saved, and says where;
/// else the file is linked only if whole with its SHA-256 (its size; EBADMSG).
pub fn mk_data_feed_end(keep: bool) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_MK_DATA_FEED, [0, 0, if keep { 2 } else { 1 }, 0, 0, 0]) }
}

/// Take the imported `name` off the volume, with its record. Needs
/// StreamImport. 0; ENOENT nothing there, EBUSY a stream still coming to it.
pub fn mk_data_remove(name: &[u8]) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_MK_DATA_REMOVE, [name.as_ptr() as u64, name.len() as u64, 0, 0, 0, 0]) }
}
