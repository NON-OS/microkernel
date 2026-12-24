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

//! The root a starter held to no root lays the work of a root start in
//! (ADR 0024, the work page): `<tree>/t.<T>.<word>`, in a tool tree with a
//! bundle, T the pid that lays it. The rule of the request gate
//! (`server/fs_gate/starter_work.rs`) and the reap of ended starters
//! (fdtable/reap.rs) read a path through this one parse. Pure.

/// A work root a path lies at or below: the root itself and the pid of
/// the starter its name carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkRoot<'a> {
    pub root: &'a str,
    pub pid: u32,
}

/// The bytes of the word of a work root, as the Terminal draws it.
pub const WORD_BYTES: usize = 16;

/// The work root the normalized `path` lies at or below, read against
/// `trees`, each tool tree beside its bundle (`tool_trees.rs` `TREES`): the
/// tree has a bundle, and the first component below it is `t.<T>.<word>`,
/// T a decimal pid with no sign and no leading zero, not 0, inside u32,
/// and the word `WORD_BYTES` lowercase letters, digits or `-`. A path of a
/// tree with no bundle, the tree itself or any other name is None.
#[must_use]
pub fn work_root<'a>(path: &'a str, trees: &[(&str, Option<&str>)]) -> Option<WorkRoot<'a>> {
    let tree = trees.iter().filter(|(_, bundle)| bundle.is_some()).find_map(|(tree, _)| {
        path.strip_prefix(tree).filter(|rest| rest.starts_with('/')).map(|_| tree.len())
    })?;
    let below = path.get(tree.checked_add(1)?..)?;
    let first = below.split('/').next()?;
    let (pid, word) = first.strip_prefix("t.")?.split_once('.')?;
    let canonical = pid.bytes().all(|b| b.is_ascii_digit()) && !pid.starts_with('0');
    let pid = pid.parse::<u32>().ok().filter(|&p| canonical && p != 0)?;
    let word_ok = word.len() == WORD_BYTES
        && word.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    let root = path.get(..tree.checked_add(1)?.checked_add(first.len())?)?;
    word_ok.then_some(WorkRoot { root, pid })
}
