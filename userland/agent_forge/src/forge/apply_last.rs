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

//! An edit of a file the worktree does not have as the coder remembers it.
//! A failed attempt is put back, and the next one is told what it wrote
//! and asked for its files whole; a model that answers with an edit of the
//! file it last wrote means that file, with the edit. Where the hunks do
//! not apply to the worktree and do apply to the file as an earlier
//! attempt of the task left it, that file with the edit is what is written:
//! the same bytes as if the model had sent the file whole.

use std::fs;
use std::path::Path;

use crate::agents::patched;

/// The file at `path` as the latest earlier attempt of task `id` that the
/// `hunks` apply to left it, with them applied; none when there is no such
/// attempt before attempt `n` in the run at `dir`.
pub fn on_last(
    dir: &Path,
    (id, n): (&str, u16),
    path: &str,
    hunks: &[(String, String)],
) -> Option<String> {
    (1..n).rev().find_map(|k| {
        let was = dir.join("wt").join(format!("{id}-{k}")).join(path);
        patched(&fs::read_to_string(was).ok()?, hunks).ok()
    })
}
