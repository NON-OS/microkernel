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

//! The renames of the `xattr_table` fuzz target: which ones rename(2) makes,
//! and what one does to the model, the name and everything under it moved.

/// What the table holds: path, name and value, oldest first.
pub type Model = Vec<(Vec<u8>, Vec<u8>, Vec<u8>)>;

fn under(p: &[u8], dir: &[u8]) -> bool {
    p.len() > dir.len() && p.starts_with(dir) && p[dir.len()] == b'/'
}

/// Only a rename rename(2) makes: not onto a directory that holds anything
/// (ENOTEMPTY), nor into or over its own tree (EINVAL).
pub fn allowed(m: &Model, from: &[u8], to: &[u8]) -> bool {
    from != to && !under(to, from) && !under(from, to) && !m.iter().any(|e| under(&e.0, to))
}

/// The name and everything under it go to `to`, over what `to` held.
pub fn moved(m: &mut Model, from: &[u8], to: &[u8]) {
    m.retain(|(p, _, _)| p != to);
    for e in m.iter_mut() {
        if e.0 == from || under(&e.0, from) {
            e.0 = [to, &e.0[from.len()..]].concat();
        }
    }
}
