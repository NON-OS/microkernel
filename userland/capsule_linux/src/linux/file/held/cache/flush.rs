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

//! `flush` writes a changed copy to the store, checking the quota when it grows or is new;
//! `flush_all` does it for every changed copy at sync and exit.

/* A copy put in the store: at close, fsync and sync, and at exit. */

use alloc::vec::Vec;

use super::super::super::{resolve, store};
use super::table::CACHE;

/*
 * Put the copy of `path` in the store, if it changed; `keep` false lets
 * it go afterwards.
 */
pub fn flush(path: &[u8], keep: bool) -> Result<(), i64> {
    /* The pages a shared map changed are those of the file: they go in first. */
    super::super::shared_maps::before_flush(path);
    let mut all = CACHE.0.borrow_mut();
    let Some(i) = all.iter().position(|e| e.path == path) else {
        return Ok(());
    };
    if all[i].dirty {
        let (len, stored) = (all[i].data.len() as u64, all[i].stored);
        /* Growing the store, or giving it a new name, is within the quota. */
        if len > stored || !all[i].in_store {
            drop(all);
            super::super::super::space::within(path)?;
            all = CACHE.0.borrow_mut();
        }
        store::write(&resolve::key(path), &all[i].data)
            .map_err(super::super::store_err::errno_of)?;
        all[i].stored = len;
        all[i].in_store = true;
        // In a kept home the write is on the disk only with its delta, which
        // the keeper makes without the copies held (a snapshot reads them).
        if crate::linux::keep::wants(path) {
            let copy = all[i].data.to_vec();
            drop(all);
            crate::linux::keep::synced(Some(path), &copy)?;
            all = CACHE.0.borrow_mut();
        }
        let Some(i) = all.iter().position(|e| e.path == path) else { return Ok(()) };
        all[i].dirty = false;
    }
    if !keep {
        all.remove(i);
    }
    Ok(())
}

/* Every changed file to the store: sync, and the exit of a process. */
pub fn flush_all() -> Result<(), i64> {
    super::super::shared_maps::before_flush_all();
    let paths: Vec<Vec<u8>> =
        CACHE.0.borrow().iter().filter(|e| e.dirty).map(|e| e.path.clone()).collect();
    paths.iter().try_for_each(|p| flush(p, true))
}
