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

//! A tree of paths standing for the vfs: each directory lists its
//! immediate children, the working directory is `/data`, and every
//! listing asked is counted.

use nonos_shell::glob::Listed;

/// Every path of the tree, a directory with a `/` after it.
pub const TREE: &[&str] = &[
    "/data/",
    "/data/a.rs",
    "/data/b.rs",
    "/data/c.txt",
    "/data/.hidden",
    "/data/src/",
    "/data/src/main.rs",
    "/data/src/lib.rs",
    "/data/src/bin/",
    "/data/docs/",
    "/data/docs/bin/",
    "/data/docs/x.md",
    "/data/my file",
    "/data/q'b",
    "/data/x[1]",
    "/toolchains/",
    "/toolchains/rust/",
    "/toolchains/rust/bin/",
    "/toolchains/rust/lib/",
];

/// The children of `dir`, as the word spells it, from `paths`.
pub fn list_in(paths: &[&str], dir: &[u8]) -> Listed {
    let dir = String::from_utf8_lossy(dir);
    let mut abs = if dir.starts_with('/') { dir.to_string() } else { format!("/data/{dir}") };
    if !abs.ends_with('/') {
        abs.push('/');
    }
    let mut out: Listed = Vec::new();
    for path in paths {
        let Some(rest) = path.strip_prefix(abs.as_str()) else { continue };
        let name = rest.strip_suffix('/').unwrap_or(rest);
        if !name.is_empty() && !name.contains('/') {
            out.push((name.as_bytes().to_vec(), rest.ends_with('/')));
        }
    }
    out
}

/// The children of `dir` in `TREE`.
pub fn list(dir: &[u8]) -> Listed {
    list_in(TREE, dir)
}
