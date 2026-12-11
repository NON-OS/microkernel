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
//! Where an agent may write: the folder rule, the sealed paths no write may
//! touch, and the folders a task may be given at all.

use alloc::vec::Vec;

/// `path` is `folder` or lies inside it.
pub fn under(path: &[u8], folder: &[u8]) -> bool {
    if path.len() < folder.len() {
        return false;
    }
    let mut i = 0;
    while i < folder.len() {
        if path[i] != folder[i] {
            return false;
        }
        i += 1;
    }
    path.len() == folder.len() || path[folder.len()] == b'/'
}

/// `path` is one of `sealed` or lies inside one.
pub fn under_any(path: &[u8], sealed: &[Vec<u8>]) -> bool {
    let mut i = 0;
    while i < sealed.len() {
        if under(path, &sealed[i]) {
            return true;
        }
        i += 1;
    }
    false
}

/// Whether a write to `path` goes ahead: the box allows it and it touches
/// no sealed test.
pub fn write_allowed(box_allows: bool, path: &[u8], sealed: &[Vec<u8>]) -> bool {
    box_allows && !under_any(path, sealed)
}

/// A task may be given `folder` to write: no sealed test is the folder, lies
/// inside it, or holds it. The graph reader refuses any other.
pub fn folder_clear(folder: &[u8], sealed: &[Vec<u8>]) -> bool {
    let mut i = 0;
    while i < sealed.len() {
        if under(&sealed[i], folder) || under(folder, &sealed[i]) {
            return false;
        }
        i += 1;
    }
    true
}
