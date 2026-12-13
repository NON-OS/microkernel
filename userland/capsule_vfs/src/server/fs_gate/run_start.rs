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

//! The start of a tool run (ADR 0006, the reclaim page). When a tool makes
//! its own run directory, the runs of its tree that ended before it, which a
//! signal kept the runner from removing, go first. Pure: the mkdir handler
//! asks the kernel for the root and removes what this names (mkdir.rs).
//!
//! A run is named only when the root the kernel answers for the caller is
//! the path made, so a live run is never named: the one live run of a tree
//! is the caller itself (one service name a tree, release at zombie), and
//! every run it names has the same word and a lower number.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::store::owned::TOOL_TREES;

/// What the create of one run removes first: ended runs of its tree.
#[derive(Debug, PartialEq, Eq)]
pub struct Reclaim {
    /// The tool tree the run is made in.
    pub tree: &'static str,
    /// `<tree>/<w>.<m>` for every ended run, each once.
    pub runs: Vec<String>,
}

/// What a mkdir without parents of the normalized `path` removes before it
/// makes it, or None. Named only when all four hold: the path is the root
/// `root` answers for the caller (asked last, and only for a run name); its
/// parent is a tool tree; its last component is a run name (run_name); and
/// it is not there yet (`exists`, as the store answers EEXIST). Then every
/// first component below the tree of a stored name, an implicit directory
/// too, that is a run name of the same word and a lower number.
pub fn run_start<'a>(
    path: &str,
    exists: bool,
    names: impl Iterator<Item = &'a str>,
    root: impl FnOnce() -> Option<String>,
) -> Option<Reclaim> {
    let (parent, last) = path.rsplit_once('/')?;
    let tree = TOOL_TREES.iter().copied().find(|t| *t == parent)?;
    let (word, n) = run_name(last)?;
    if exists || root().as_deref() != Some(path) {
        return None;
    }
    let mut runs: Vec<String> = Vec::new();
    for name in names {
        let Some(below) = name.strip_prefix(tree).and_then(|r| r.strip_prefix('/')) else {
            continue;
        };
        let first = below.split_once('/').map_or(below, |(first, _)| first);
        if run_name(first).is_some_and(|(w, m)| w == word && m < n) {
            let run = format!("{tree}/{first}");
            if !runs.contains(&run) {
                runs.push(run);
            }
        }
    }
    Some(Reclaim { tree, runs })
}

/// The word and number of `name` when it is exactly what `run_root` of the
/// kernel writes, `format!("{w:016x}.{n}")`: sixteen lowercase hex digits,
/// a dot, and a decimal with no sign and no leading zero, both inside u64.
/// Every other name, `<w>.01` or `<W>.1` or a number past u64, is None.
pub fn run_name(name: &str) -> Option<(u64, u64)> {
    let (w, n) = name.split_once('.')?;
    let word = u64::from_str_radix(w, 16).ok()?;
    let number = n.parse::<u64>().ok()?;
    (format!("{word:016x}.{number}") == name).then_some((word, number))
}

/// The one line vfs prints when a reclaim removes any run.
pub fn reclaim_line(reclaim: &Reclaim) -> String {
    format!("[VFS] run reclaim {} {}", reclaim.tree, reclaim.runs.len())
}
