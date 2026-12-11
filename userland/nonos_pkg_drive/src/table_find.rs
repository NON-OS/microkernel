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

//! Finding entries in a checked table: by path, the children of a directory, and
//! a file by the SHA-256 its catalogue pins.

use core::cmp::Ordering;

use crate::entry::Entry;
use crate::table::Table;

impl Table {
    /// The entry at `path`, by bisection over the sorted paths.
    pub fn find(&self, path: &[u8]) -> Option<Entry<'_>> {
        let (mut lo, mut hi) = (0, self.len());
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            let e = self.entry(mid).ok()?;
            match e.path.cmp(path) {
                Ordering::Equal => return Some(e),
                Ordering::Less => lo = mid + 1,
                Ordering::Greater => hi = mid,
            }
        }
        None
    }

    /// The first index whose path is not below `key`.
    fn lower(&self, key: &[u8]) -> usize {
        let (mut lo, mut hi) = (0, self.len());
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            match self.entry(mid) {
                Ok(e) if e.path < key => lo = mid + 1,
                _ => hi = mid,
            }
        }
        lo
    }

    /// The entries directly in `dir` ("" for the root), in path order. Every
    /// path under a directory starts with "dir/", so they lie together from
    /// the first such path; "dir-x" may sort between "dir" and them.
    pub fn children<'t>(&'t self, dir: &'t [u8]) -> impl Iterator<Item = Entry<'t>> + 't {
        let at = if dir.is_empty() { 0 } else { self.lower(&[dir, &b"/"[..]].concat()) };
        (at..self.len())
            .map_while(move |i| self.entry(i).ok())
            .take_while(move |e| dir.is_empty() || under(e.path, dir))
            .filter(move |e| {
                let rest = if dir.is_empty() { e.path } else { &e.path[dir.len() + 1..] };
                !rest.contains(&b'/')
            })
    }

    /// The file whose catalogue SHA-256 is `want`: how a model is opened.
    pub fn by_sha256(&self, want: &[u8; 32]) -> Option<Entry<'_>> {
        (0..self.len()).filter_map(|i| self.entry(i).ok()).find(|e| e.sha256 == Some(*want))
    }
}

/// `p` lies under directory `dir`: it starts with "dir/".
fn under(p: &[u8], dir: &[u8]) -> bool {
    p.len() > dir.len() && p.starts_with(dir) && p[dir.len()] == b'/'
}
