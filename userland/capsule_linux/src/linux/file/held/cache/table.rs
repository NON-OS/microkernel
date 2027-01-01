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

//! The copy table `CACHE`: one `Entry` per path with its bytes, dirty flag, stored length
//! and mtime, and MAX_FILE as the largest the size of the home.

/* The family copies, one per path, and the lookups on them. */

use alloc::vec::Vec;
use core::cell::RefCell;

use super::super::super::system::declared::FILE_MOST;
use super::kernel_pages::KernelPages;
use super::room::Bytes;

/*
 * The most a family may hold of one file while writing it: the largest file
 * the store keeps (declared::FILE_MOST), as a build home can hold a linked
 * program larger than any listed home; a smaller home is full first, and
 * says so. The copies together are held to the quota all the same
 * (space/quota), so the memory they take is bounded by it, not by this.
 */
pub const MAX_FILE: usize = FILE_MOST as usize;

pub(super) struct Entry {
    pub(super) path: Vec<u8>,
    pub(super) data: Bytes<KernelPages>,
    pub(super) dirty: bool,
    /* How long the file is in the store, which `data` replaces at flush. */
    pub(super) stored: u64,
    /*
     * Whether the store has a name for the file: false for one made here
     * and not yet flushed, which the names quota counts all the same.
     */
    pub(super) in_store: bool,
    /* Wall-clock milliseconds of the last change, which stat reports. */
    pub(super) mtime_ms: u64,
}

pub(super) fn now() -> u64 {
    u64::try_from(nonos_libc::mk_time_millis()).unwrap_or(0)
}

pub(super) struct Cache(pub(super) RefCell<Vec<Entry>>);

/*
 * SAFETY: one personality process serves one family from one serve loop,
 * answering one call at a time, so no two borrows can overlap.
 */
unsafe impl Sync for Cache {}

pub(super) static CACHE: Cache = Cache(RefCell::new(Vec::new()));

pub(super) fn with<T>(path: &[u8], f: impl FnOnce(&mut Entry) -> T) -> Option<T> {
    CACHE.0.borrow_mut().iter_mut().find(|e| e.path == path).map(f)
}

pub fn held(path: &[u8]) -> bool {
    with(path, |_| ()).is_some()
}

pub fn size(path: &[u8]) -> Option<u64> {
    with(path, |e| e.data.len() as u64)
}

pub fn mtime(path: &[u8]) -> Option<u64> {
    with(path, |e| e.mtime_ms)
}
