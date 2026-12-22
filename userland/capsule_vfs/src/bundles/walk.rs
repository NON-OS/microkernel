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

//! The children of a directory of one table, in byte order, found by
//! halving: the paths below a directory lie together in the sorted table,
//! and a child holding a subtree is passed over with one more search, so
//! a page costs its own children, never the table.

use alloc::string::String;
use alloc::vec::Vec;

use nonos_toolchain_bundle::{Index, Kind};

/// The first entry of `index` at or after `key`.
pub(super) fn first_at(index: &Index<'_>, key: &str) -> u32 {
    let (mut lo, mut hi) = (0u32, index.len());
    while lo < hi {
        let mid = lo.saturating_add(hi.saturating_sub(lo) / 2);
        match index.get(mid) {
            Some(e) if e.path < key => lo = mid.saturating_add(1),
            Some(_) | None => hi = mid,
        }
    }
    lo
}

/// The children of `dir` ("" for the root of the bundle) in one table,
/// each once, after `after` when one is given; part entries are none.
pub(super) struct Kids<'a> {
    index: Index<'a>,
    prefix: String,
    after: Option<String>,
    at: u32,
}

impl<'a> Kids<'a> {
    pub(super) fn new(index: Index<'a>, dir: &str, after: Option<&str>) -> Kids<'a> {
        let prefix = if dir.is_empty() { String::new() } else { [dir, "/"].concat() };
        let at = first_at(&index, &[prefix.as_str(), after.unwrap_or("")].concat());
        Kids { index, prefix, after: after.map(String::from), at }
    }
}

impl<'a> Iterator for Kids<'a> {
    /// The name of a child and whether it is a directory.
    type Item = (&'a str, bool);

    fn next(&mut self) -> Option<(&'a str, bool)> {
        loop {
            let e = self.index.get(self.at)?;
            let rest = e.path.strip_prefix(self.prefix.as_str())?;
            if let Some((child, _)) = rest.split_once('/') {
                // Below a child: '0' is the byte after '/', so this is the
                // first path past every path under it.
                self.at = first_at(&self.index, &[self.prefix.as_str(), child, "0"].concat());
                continue;
            }
            self.at = self.at.checked_add(1)?;
            if e.kind == Kind::Part || self.after.as_deref() == Some(rest) {
                continue;
            }
            return Some((rest, e.kind == Kind::Directory));
        }
    }
}

/// The children of several tables merged in byte order, a name held by
/// more than one given once; `emit` says whether to go on.
pub(super) fn merged<'a>(walks: &mut [Kids<'a>], mut emit: impl FnMut(&'a str, bool) -> bool) {
    let mut heads: Vec<Option<(&'a str, bool)>> = walks.iter_mut().map(Iterator::next).collect();
    while let Some(least) = heads.iter().flatten().map(|h| h.0).min() {
        let mut dir = false;
        for (walk, head) in walks.iter_mut().zip(heads.iter_mut()) {
            if let Some((name, d)) = *head {
                if name == least {
                    dir |= d;
                    *head = walk.next();
                }
            }
        }
        if !emit(least, dir) {
            return;
        }
    }
}

/// One entry, a length byte and the name, unless it does not fit; false
/// once the budget is spent. A name over 255 bytes is never listed.
pub(super) fn put_entry(out: &mut Vec<u8>, max_bytes: usize, parts: &[&str], is_dir: bool) -> bool {
    let mut name = parts.concat().into_bytes();
    if is_dir {
        name.push(b'/');
    }
    let Ok(len) = u8::try_from(name.len()) else { return true };
    if out.len().saturating_add(1).saturating_add(name.len()) > max_bytes {
        return false;
    }
    out.push(len);
    out.extend_from_slice(&name);
    true
}
