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

//! Writing a logical page, and growing a thought by one page.

use super::types::{Kv, KvError, PageId, Pool};

/// Where a write to a logical page goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Write {
    /// The thought holds the page alone: write it in place.
    InPlace(PageId),
    /// The page was shared: the thought now holds `to`, a page of its own,
    /// and the caller copies `from` into `to` before writing it. `from` is
    /// left to the thoughts that still share it, unchanged.
    Copy { from: PageId, to: PageId },
}

/// Take a free page, counted once. None when the pool is empty.
fn take(pool: &mut Pool) -> Option<PageId> {
    let p = pool.free.pop()?;
    pool.refs[p as usize] = 1;
    Some(p)
}

/// Prepare logical page `i` of `kv` for a write. A page the thought holds
/// alone is written in place; a shared one is replaced in this thought by a
/// fresh page and its share given back, so no other thought sees the write.
pub fn write(pool: &mut Pool, kv: &mut Kv, i: usize) -> Result<Write, KvError> {
    if i >= kv.pages.len() {
        return Err(KvError::Past);
    }
    let p = kv.pages[i];
    if pool.shares(p) <= 1 {
        return Ok(Write::InPlace(p));
    }
    let q = take(pool).ok_or(KvError::Full)?;
    pool.refs[p as usize] -= 1;
    kv.pages[i] = q;
    Ok(Write::Copy { from: p, to: q })
}

/// A new page at the end of `kv`, held by it alone.
pub fn append(pool: &mut Pool, kv: &mut Kv) -> Result<PageId, KvError> {
    let q = take(pool).ok_or(KvError::Full)?;
    kv.pages.push(q);
    Ok(q)
}
