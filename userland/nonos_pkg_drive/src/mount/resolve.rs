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

//! A path inside the drive to the entry it names, following symbolic links
//! part by part: a relative target is joined to the directory of its link, ".."
//! goes up but never past the root of the drive, an absolute target is refused,
//! and at most HOPS links are followed in one lookup.

use alloc::string::String;
use alloc::vec::Vec;

use crate::entry::Kind;
use crate::table::Table;

/// The most links one lookup follows.
pub const HOPS: usize = 8;

/// The path of the entry, links followed, or None: no such entry, a part
/// that is not a directory, a link out of the drive, or too many hops.
pub fn resolve(t: &Table, path: &str) -> Option<String> {
    let mut todo: Vec<String> = path.split('/').rev().filter(|p| !p.is_empty()).map(String::from).collect();
    let mut at: Vec<String> = Vec::new();
    let mut hops = 0;
    while let Some(part) = todo.pop() {
        match part.as_str() {
            "." => continue,
            ".." => {
                at.pop()?;
                continue;
            }
            _ => {}
        }
        at.push(part);
        let here = at.join("/");
        let e = t.find(here.as_bytes())?;
        if e.kind == Kind::Link {
            hops += 1;
            let target = core::str::from_utf8(e.link).ok()?;
            if hops > HOPS || target.starts_with('/') {
                return None;
            }
            at.pop();
            target.split('/').rev().filter(|p| !p.is_empty()).for_each(|p| todo.push(String::from(p)));
        } else if e.kind == Kind::File && !todo.is_empty() {
            return None;
        }
    }
    Some(at.join("/"))
}
