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

//! Listing under a directory of the drive, as the vfs lists: every path
//! under it with the root of the mount in front, a directory with a '/'
//! after, each as a length byte and the name, within a byte budget.

use alloc::vec::Vec;

use crate::entry::Kind;
use crate::reader::Sectors;

use super::handles::Mount;

impl<S: Sectors> Mount<S> {
    /// `under` is a directory inside the drive ("" for its root), `root`
    /// the path of the mount, such as "/pkg". Names over 255 bytes, and any
    /// past `max_bytes`, are left out.
    pub fn list(&self, under: &str, root: &str, max_bytes: usize) -> Vec<u8> {
        let under = under.trim_matches('/');
        let mut out = Vec::new();
        for i in 0..self.drive.table.len() {
            let Ok(e) = self.drive.table.entry(i) else { break };
            let inside = under.is_empty()
                || (e.path.len() > under.len()
                    && e.path.starts_with(under.as_bytes())
                    && e.path[under.len()] == b'/');
            if !inside {
                continue;
            }
            let mut name = Vec::with_capacity(root.len() + 1 + e.path.len() + 1);
            name.extend_from_slice(root.as_bytes());
            name.push(b'/');
            name.extend_from_slice(e.path);
            if e.kind == Kind::Dir {
                name.push(b'/');
            }
            if name.len() > 255 || out.len() + 1 + name.len() > max_bytes {
                continue;
            }
            out.push(name.len() as u8);
            out.extend_from_slice(&name);
        }
        out
    }

    /// Each path below `under`, a directory inside the drive ("" for its
    /// root), relative to it, and whether it is a directory. The children
    /// of a directory are found from these one page at a time, as a
    /// listing within a byte budget leaves names out with no error.
    pub fn each_below(&self, under: &str, mut f: impl FnMut(&[u8], bool)) {
        let under = under.trim_matches('/');
        for i in 0..self.drive.table.len() {
            let Ok(e) = self.drive.table.entry(i) else { break };
            let rest = if under.is_empty() {
                Some(e.path)
            } else {
                e.path.strip_prefix(under.as_bytes()).and_then(|r| r.strip_prefix(b"/"))
            };
            if let Some(rest) = rest.filter(|r| !r.is_empty()) {
                f(rest, e.kind == Kind::Dir);
            }
        }
    }
}
