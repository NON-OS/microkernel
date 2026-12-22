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

//! The second step of the tool form of `MkProcSpawn` (ADR 0006, the route
//! page), after the copies, which yield: the caller is asked about again,
//! as the kernel reads it now, and the run it holds must be the run the
//! root was held below in step 1 (tool_admit.rs), and the root is held
//! strictly below it again. Then the authority, the caps with the console
//! grants, the tool tree the install recorded from the signed namespace,
//! and the line printed before the start.
//! Pure: the kernel reads are behind `Live` (from_vfs/load/tool_child.rs).

extern crate alloc;

use alloc::string::String;

use super::child_root::{child_root, holds};
use super::rules::{local_admit, normalize};
use super::tool_admit::First;
use super::tool_trees::ToolTree;
use super::tool_why::Why;

/// EACCES (syscall/microkernel/errnos.rs): no developer authority.
pub const EACCES: i64 = -13;

/// The kernel reads the second step asks, each of the caller.
pub trait Live {
    type Auth;
    /// The process of the caller is attested, and its pid is the caller.
    fn same_parent(&self) -> bool;
    /// The start rule admits the tool form for the caller.
    fn start_rule(&self) -> bool;
    /// The live children and the depth of the caller are within bounds.
    fn under_limit(&self) -> bool;
    /// The file root of the caller, read again (`process::file_root`).
    fn run(&self) -> Option<Option<String>>;
    /// The developer authority of the enrolled local root.
    fn authority(&self) -> Option<Self::Auth>;
    /// The caps of the caller, read again.
    fn held(&self) -> Option<u64>;
    /// The tool tree of the signed namespace of the caller, as its install
    /// recorded it (runner/install/tool_finish.rs).
    fn tree(&self) -> Option<&'static ToolTree>;
}

/// What the second step admits: the caps with the console grants, the
/// authority, the tool tree of the caller and the root of the child.
#[derive(Debug, PartialEq, Eq)]
pub struct Second<A> {
    pub caps: u64,
    pub authority: A,
    pub tree: &'static ToolTree,
    pub root: String,
}

/// The second step as its errno, the answer the caller gets.
pub fn step_two<L: Live>(live: &L, first: &First, grants: u64) -> Result<Second<L::Auth>, i64> {
    step_two_why(live, first, grants).map_err(Why::errno)
}

/// The second step, in its order; each answer stops the rest and no read
/// after it is made. `grants` are the console grants of the image.
pub fn step_two_why<L: Live>(live: &L, first: &First, grants: u64) -> Result<Second<L::Auth>, Why> {
    if !live.same_parent() {
        return Err(Why::Parent);
    }
    if !live.start_rule() {
        return Err(Why::StartRule);
    }
    if !live.under_limit() {
        return Err(Why::Limit);
    }
    // A pid ended and handed out again during the copies holds another
    // run, or none: only the run of step 1 is taken.
    let run = live.run().flatten().and_then(|r| normalize(&r));
    if run.as_deref() != Some(first.run.as_str()) {
        return Err(Why::Run);
    }
    // The root the child is started at is the one held here, strictly
    // below the run read again, never a root read a third time.
    let root = child_root(run.as_deref(), first.root.as_bytes());
    let root = root.filter(|r| *r == first.root).ok_or(Why::Root)?;
    let authority = live.authority().ok_or(Why::NoRoot)?;
    let held = live.held().ok_or(Why::Caps)?;
    let caps = local_admit(true, first.caps | grants, held).map_err(|_| Why::Caps)?;
    // The tree of the signed namespace, never one read off the path.
    let tree = live.tree().filter(|t| holds(t, &first.run)).ok_or(Why::Tree)?;
    Ok(Second { caps, authority, tree, root })
}

/// The line printed before the start of a tool child. A named start
/// prints `image=<name>`, the name of an image the kernel carries, before the
/// root. The root is the last field, and child_root.rs admits in it
/// printable ASCII alone, no space and no `=`: it forges no field and no line.
pub fn tool_line(
    t: &ToolTree,
    pid: u32,
    short: &str,
    caps: u64,
    image: Option<&str>,
    root: &str,
) -> String {
    let tool = t.service.strip_prefix("tool.").unwrap_or(t.service);
    let image = image.map(|i| alloc::format!(" image={i}")).unwrap_or_default();
    alloc::format!(
        "[TOOL-START] tool={tool} pid={pid} measurement={short} caps={caps:#x}{image} root={root}"
    )
}
