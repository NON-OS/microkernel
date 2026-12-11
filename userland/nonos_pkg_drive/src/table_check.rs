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

//! The rules every entry table keeps, checked before a reader uses it: a
//! path the vfs can take, sorted and unique, under a directory the table
//! has, and a file bytes inside the data.

use crate::entry::Kind;
use crate::error::Error;
use crate::layout::PATH_MAX;
use crate::table::Table;

pub fn check(t: &Table, data_bytes: u64) -> Result<(), Error> {
    let mut last: Option<&[u8]> = None;
    for i in 0..t.len() {
        let e = t.entry(i)?;
        if !path_ok(e.path) {
            return Err(Error::Table("a path with an empty, '.' or '..' part, or a NUL"));
        }
        if last.is_some_and(|l| l >= e.path) {
            return Err(Error::Table("paths out of order, or one twice"));
        }
        last = Some(e.path);
        if e.mode > 0o7777 {
            return Err(Error::Table("a mode past 0o7777"));
        }
        let fits = e.offset.checked_add(e.size).is_some_and(|end| end <= data_bytes);
        let ok = match e.kind {
            Kind::File => fits && e.link.is_empty(),
            Kind::Dir => e.offset == 0 && e.size == 0 && e.link.is_empty() && e.sha256.is_none(),
            Kind::Link => {
                e.offset == 0
                    && e.size == 0
                    && e.sha256.is_none()
                    && (1..=PATH_MAX).contains(&e.link.len())
                    && !e.link.contains(&0)
            }
        };
        if !ok {
            return Err(Error::Table("an entry's fields do not fit its kind"));
        }
        if let Some(cut) = e.path.iter().rposition(|b| *b == b'/') {
            let parent = t.find(&e.path[..cut]);
            if !parent.is_some_and(|p| p.kind == Kind::Dir) {
                return Err(Error::Table("an entry whose parent is no directory in the table"));
            }
        }
    }
    Ok(())
}

/// A path from the root: 1 to PATH_MAX bytes, no NUL, and parts split by
/// one '/' each, none empty, '.' or '..'.
pub fn path_ok(p: &[u8]) -> bool {
    (1..=PATH_MAX).contains(&p.len())
        && !p.contains(&0)
        && p.split(|b| *b == b'/').all(|part| !part.is_empty() && part != b"." && part != b"..")
}
