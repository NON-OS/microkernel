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

// The entries of a directory from an OP_LIST reply. The listing is asked
// with LIST_LINKS, so a link the process made ends in a NUL and reads as a
// link; a link of another process stays a name, as this process may not
// follow it (capsule_vfs store/fdtable/shown.rs).

use super::transport::{path_body, LIST_LINKS};
use crate::io;
use crate::path::Path;
use crate::vec::Vec;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Kind {
    File,
    Dir,
    Link,
}

/// The OP_LIST body for the directory `p`: every stored path below it,
/// with the links of `pid` marked.
pub(crate) fn body(pid: u32, p: &Path) -> io::Result<Vec<u8>> {
    let mut body = path_body(pid, p)?;
    body.push(LIST_LINKS);
    Ok(body)
}

/// The children of the directory `at` ("" for the root) in `list`, once
/// each. OP_LIST answers every stored name below the path at every depth,
/// so a child is the first component under "<at>/", and is a directory if
/// any sighting has a component after it. Taken as they came, a listing
/// held the directory itself, and remove_dir_all recursed into its own path
/// until the stack ran out.
pub(crate) fn children<'a>(mut list: &'a [u8], at: &[u8]) -> Vec<(&'a str, Kind)> {
    let mut out: Vec<(&str, Kind)> = Vec::new();
    while let Some((&len, rest)) = list.split_first() {
        let Some((key, tail)) = rest.split_at_checked(usize::from(len)) else { break };
        list = tail;
        let (key, marked) = match key.split_last() {
            Some((0, bare)) => (bare, true),
            _ => (key, false),
        };
        let Some(rest) = key.strip_prefix(at).and_then(|r| r.strip_prefix(b"/")) else {
            continue;
        };
        let end = rest.iter().position(|b| *b == b'/').unwrap_or(rest.len());
        let Ok(name) = crate::str::from_utf8(&rest[..end]) else { continue };
        // Never an entry, as the C library readdir agrees: no name, the
        // directory itself or its parent, or a name holding NUL, which a
        // second mark would be.
        if name.is_empty() || name == "." || name == ".." || name.contains('\0') {
            continue;
        }
        let kind = match (end < rest.len(), marked) {
            (true, _) => Kind::Dir,
            (false, true) => Kind::Link,
            (false, false) => Kind::File,
        };
        match out.iter_mut().find(|e| e.0 == name) {
            Some(seen) if kind == Kind::Dir => seen.1 = Kind::Dir,
            Some(_) => {}
            None => out.push((name, kind)),
        }
    }
    out
}
