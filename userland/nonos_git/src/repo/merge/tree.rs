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
//! Merging three trees path by path, as merge-ort does without renames.

extern crate alloc;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::index::IndexEntry;
use crate::merge::{merge_file, Level};
use crate::object::ObjectKind;
use crate::odb::{read_object, write_object};
use crate::oid::ObjectId;
use crate::storage::Storage;
use crate::tree::Mode;

use super::super::error::RepoError;

/// What became of one path.
pub enum Resolved {
    /// Taken as is, or merged cleanly: one entry at stage 0.
    Clean { mode: Mode, id: ObjectId },
    /// Gone from the result.
    Removed,
    /// Left for the person: the index holds the base, ours and theirs at
    /// stages 1 to 3 (each when it exists), and the work tree holds
    /// `worktree`, or nothing when it is None.
    Conflict { stages: [Option<(Mode, ObjectId)>; 3], worktree: Option<(Mode, Vec<u8>)> },
}

/// The merge of every path, in path order, and the lines git prints for it.
pub struct TreeMerge {
    pub paths: Vec<(String, Resolved)>,
    pub messages: Vec<String>,
    pub conflicts: usize,
}

type Entry = (Mode, ObjectId);

/// Merge the flattened trees `base`, `ours` and `theirs` (each sorted by
/// path). `name1` and `name2` label conflicts (`HEAD` and the branch named).
pub fn merge_trees<S: Storage>(
    storage: &mut S,
    git_dir: &str,
    base: &[IndexEntry],
    ours: &[IndexEntry],
    theirs: &[IndexEntry],
    name1: &str,
    name2: &str,
) -> Result<TreeMerge, RepoError> {
    let mut all: Vec<&str> =
        base.iter().chain(ours).chain(theirs).map(|e| e.path.as_str()).collect();
    all.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    all.dedup();
    let find = |list: &[IndexEntry], path: &str| -> Option<Entry> {
        list.binary_search_by(|e| e.path.as_bytes().cmp(path.as_bytes()))
            .ok()
            .map(|i| (list[i].mode, list[i].id))
    };
    let mut out =
        TreeMerge { paths: Vec::with_capacity(all.len()), messages: Vec::new(), conflicts: 0 };
    for path in all {
        let (b, o, t) = (find(base, path), find(ours, path), find(theirs, path));
        let resolved = merge_path(storage, git_dir, path, b, o, t, name1, name2, &mut out)?;
        out.paths.push((String::from(path), resolved));
    }
    Ok(out)
}

#[allow(clippy::too_many_arguments)]
fn merge_path<S: Storage>(
    storage: &mut S,
    git_dir: &str,
    path: &str,
    b: Option<Entry>,
    o: Option<Entry>,
    t: Option<Entry>,
    name1: &str,
    name2: &str,
    out: &mut TreeMerge,
) -> Result<Resolved, RepoError> {
    let keep = |e: Option<Entry>| match e {
        Some((mode, id)) => Resolved::Clean { mode, id },
        None => Resolved::Removed,
    };
    // One side left it as the base had it, or both did the same: take the other.
    if o == t {
        return Ok(keep(o));
    }
    if o == b {
        return Ok(keep(t));
    }
    if t == b {
        return Ok(keep(o));
    }
    match (o, t) {
        (Some(om), Some(tm)) => {
            let mode = match merge_mode(b.map(|e| e.0), om.0, tm.0) {
                Some(mode) => mode,
                None => {
                    out.messages
                        .push(format!("CONFLICT (mode): {path} has different modes on each side"));
                    return conflict(storage, git_dir, b, o, t, Some(om), out);
                }
            };
            let regular = |m: Mode| matches!(m, Mode::File | Mode::Executable);
            if !(regular(om.0) && regular(tm.0) && b.is_none_or(|e| regular(e.0))) {
                // Symlinks and submodules are not merged line by line.
                out.messages.push(format!("CONFLICT (content): Merge conflict in {path}"));
                return conflict(storage, git_dir, b, o, t, Some(om), out);
            }
            out.messages.push(format!("Auto-merging {path}"));
            let base_bytes = match b {
                Some((_, id)) => blob(storage, git_dir, &id)?,
                None => Vec::new(),
            };
            let ours_bytes = blob(storage, git_dir, &om.1)?;
            let theirs_bytes = blob(storage, git_dir, &tm.1)?;
            if [&base_bytes, &ours_bytes, &theirs_bytes]
                .iter()
                .any(|c| c[..c.len().min(8000)].contains(&0))
            {
                out.messages.push(format!(
                    "warning: Cannot merge binary files: {path} ({name1} vs. {name2})"
                ));
                out.messages.push(format!("CONFLICT (content): Merge conflict in {path}"));
                return conflict(storage, git_dir, b, o, t, Some(om), out);
            }
            let merged = merge_file(
                &base_bytes,
                &ours_bytes,
                &theirs_bytes,
                name1.as_bytes(),
                name2.as_bytes(),
                Level::Zealous,
            )
            .ok_or(RepoError::WrongKind)?;
            if merged.conflicts == 0 {
                let id = write_object(storage, git_dir, ObjectKind::Blob, &merged.content)?;
                return Ok(Resolved::Clean { mode, id });
            }
            let kind = if b.is_none() { "add/add" } else { "content" };
            out.messages.push(format!("CONFLICT ({kind}): Merge conflict in {path}"));
            out.conflicts += 1;
            Ok(Resolved::Conflict { stages: [b, o, t], worktree: Some((mode, merged.content)) })
        }
        (Some(om), None) => {
            out.messages.push(format!(
                "CONFLICT (modify/delete): {path} deleted in {name2} and modified in {name1}.  Version {name1} of {path} left in tree."
            ));
            conflict(storage, git_dir, b, o, t, Some(om), out)
        }
        (None, Some(tm)) => {
            out.messages.push(format!(
                "CONFLICT (modify/delete): {path} deleted in {name1} and modified in {name2}.  Version {name2} of {path} left in tree."
            ));
            conflict(storage, git_dir, b, o, t, Some(tm), out)
        }
        // Both removed it: `o == t` above.
        (None, None) => Ok(Resolved::Removed),
    }
}

/// The mode the result takes: the side's that changed it, or None when both
/// changed it differently.
fn merge_mode(b: Option<Mode>, o: Mode, t: Mode) -> Option<Mode> {
    if o == t {
        Some(o)
    } else if Some(o) == b {
        Some(t)
    } else if Some(t) == b {
        Some(o)
    } else {
        None
    }
}

/// A conflict that leaves `left`'s content in the work tree.
fn conflict<S: Storage>(
    storage: &S,
    git_dir: &str,
    b: Option<Entry>,
    o: Option<Entry>,
    t: Option<Entry>,
    left: Option<Entry>,
    out: &mut TreeMerge,
) -> Result<Resolved, RepoError> {
    out.conflicts += 1;
    let worktree = match left {
        Some((mode, id)) => Some((mode, blob(storage, git_dir, &id)?)),
        None => None,
    };
    Ok(Resolved::Conflict { stages: [b, o, t], worktree })
}

fn blob<S: Storage>(storage: &S, git_dir: &str, id: &ObjectId) -> Result<Vec<u8>, RepoError> {
    let (kind, content) = read_object(storage, git_dir, id)?;
    match kind {
        ObjectKind::Blob => Ok(content),
        _ => Err(RepoError::WrongKind),
    }
}
