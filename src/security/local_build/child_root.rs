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

//! The root of a child a tool starts (ADR 0006, step 1 of the route page):
//! strictly below the child tree `<run>/child` of the run of the caller,
//! both normalized first. Every form that roots a child of a tool asks
//! this one rule: the tool form (tool_admit.rs) and the named start of a
//! tool image, C1 of the go run page. Siblings below the child tree are
//! kept apart by the runner, not here. Pure.

extern crate alloc;

use alloc::string::String;

use super::rules::normalize;
use super::tool_trees::{ToolTree, TOOL_TREES};

/// The child tree below a run root; a child root lies one whole
/// component or more below it, never at it.
pub const CHILD: &str = "/child";

/// The normalized root `asked`, when it lies strictly below
/// `<run>/child` of `run`, the file root of the caller. None, EINVAL at
/// every call site, for a caller with no root or with the whole store as
/// its run; a root with a byte that is not printable ASCII, a space or
/// `=`, a relative root or one that climbs above `/`; and a root at the
/// run, at the child tree, or outside it. The caller uses the returned
/// root and never the asked bytes again.
pub fn child_root(run: Option<&str>, asked: &[u8]) -> Option<String> {
    run_and_root(run, asked).map(|(_, root)| root)
}

/// The normalized run and the root `child_root` answers, from one test.
pub fn run_and_root(run: Option<&str>, asked: &[u8]) -> Option<(String, String)> {
    // A caller with no root is refused. A run of `/`, the whole store,
    // roots no child either: a normalized root less its first `/` never
    // starts with `/child`.
    let run = normalize(run?)?;
    // The root is printed last on the `[TOOL-START]` line: printable ASCII
    // alone, and neither a space nor `=`, so no byte of it ends that line,
    // starts another or reads as a field after the ones the kernel printed.
    if asked.iter().any(|&b| !b.is_ascii_graphic() || b == b'=') {
        return None;
    }
    let asked = core::str::from_utf8(asked).ok()?;
    let root = normalize(asked)?;
    let below = root.strip_prefix(run.as_str())?.strip_prefix(CHILD)?;
    // A separator first: `<run>/childx` is outside, and `<run>/child`
    // itself (`below` empty) is not strictly inside. A normalized root
    // has no trailing `/`, so a separator is followed by a component.
    if !below.starts_with('/') {
        return None;
    }
    Some((run, root))
}

/// The tool tree a run root lies strictly below, by whole components;
/// None for a tree itself or a path in no tree.
pub fn tool_of(run: &str) -> Option<&'static ToolTree> {
    TOOL_TREES.iter().find(|t| holds(t, run))
}

/// Whether `run` lies strictly below `tree`, by whole components.
pub fn holds(tree: &ToolTree, run: &str) -> bool {
    let rest = run.strip_prefix(tree.tree).and_then(|r| r.strip_prefix('/'));
    rest.is_some_and(|r| !r.is_empty())
}
