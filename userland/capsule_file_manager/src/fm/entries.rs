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

extern crate alloc;

use alloc::{collections::BTreeSet, string::String, vec::Vec};

// The manager's own sidecar blobs live under a reserved prefix. The store is a
// flat path table and synthesizes directories from path prefixes, so without
// this the namespace would surface as a `.files/` folder in the user's root.
pub const RESERVED_PREFIX: &str = "/.files";

#[derive(Clone)]
pub struct Entry {
    pub label: String,
    pub full_path: String,
    pub is_dir: bool,
    pub size: Option<u64>,
    pub mtime: u64,
    pub writable: bool,
}

/// The entries directly under `prefix`, one per name, in the order the
/// paths first name them. A name seen once is kept in a set, so a folder
/// of n paths costs n log n, not n squared.
pub fn build_entries(prefix: &str, paths: &[String]) -> Vec<Entry> {
    let mut out = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for path in paths {
        let Some(rest) = path.strip_prefix(prefix) else { continue };
        if rest.is_empty() {
            continue;
        }
        let cut = rest.find('/').unwrap_or(rest.len());
        let name = &rest[..cut];
        let is_dir = cut < rest.len();
        let mut label = String::from(name);
        let full_path = if is_dir {
            label.push('/');
            alloc::format!("{prefix}{name}/")
        } else {
            alloc::format!("{prefix}{name}")
        };
        if name.is_empty() || full_path.starts_with(RESERVED_PREFIX) {
            continue;
        }
        if !seen.insert(full_path.clone()) {
            continue;
        }
        out.push(Entry { label, full_path, is_dir, size: None, mtime: 0, writable: true });
    }
    out
}
