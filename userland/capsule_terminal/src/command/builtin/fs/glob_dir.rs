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

//! The listing a pattern of the line is matched against: the immediate
//! children of a directory as the vfs reports them, each with whether it
//! is a directory. A directory the vfs cannot list lists nothing, as a
//! POSIX shell treats a directory it cannot read.

use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs;
use nonos_shell::glob::Listed;

use super::{abspath, pid};
use crate::term::state::State;

/// The children of `dir`, named as the word spells it: `""` is the
/// working directory, any other is resolved against it.
pub fn glob_dir(state: &mut State, dir: &[u8]) -> Listed {
    let owner = pid(state);
    let mut base = abspath(state, if dir.is_empty() { b"." } else { dir });
    if base.last() != Some(&b'/') {
        base.push(b'/');
    }
    let Ok(paths) = vfs::list_paths(owner, &base) else { return Vec::new() };
    let mut seen: Listed = Vec::new();
    for path in &paths {
        let Some(rest) = path.as_bytes().strip_prefix(base.as_slice()) else { continue };
        let cut = rest.iter().position(|&c| c == b'/').unwrap_or(rest.len());
        let (name, below) = rest.split_at(cut);
        if name.is_empty() {
            continue;
        }
        seen.push((name.to_vec(), !below.is_empty()));
    }
    // Every path below a child names it again: one entry each, a directory
    // when any of them goes below it.
    seen.sort_unstable();
    seen.dedup_by(|later, kept| {
        let same = later.0 == kept.0;
        kept.1 |= same && later.1;
        same
    });
    seen
}
