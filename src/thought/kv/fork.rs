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

//! `fork`: a child that shares every page of its parent.

use alloc::vec::Vec;

use super::types::{Kv, KvError, Pool, MAX_SHARE};

/// A child of `parent` holding a share of each of its pages. No page is
/// copied and none is allocated; the count of each page goes up by one. Refused,
/// changing nothing, if any page is already shared `MAX_SHARE` times.
pub fn fork(pool: &mut Pool, parent: &Kv) -> Result<Kv, KvError> {
    let mut i = 0;
    while i < parent.pages.len() {
        if pool.shares(parent.pages[i]) >= MAX_SHARE {
            return Err(KvError::Shared);
        }
        i += 1;
    }
    let mut pages = Vec::with_capacity(parent.pages.len());
    i = 0;
    while i < parent.pages.len() {
        let p = parent.pages[i];
        pool.refs[p as usize] += 1;
        pages.push(p);
        i += 1;
    }
    Ok(Kv { pages })
}
