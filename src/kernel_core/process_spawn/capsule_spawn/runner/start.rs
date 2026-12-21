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

//! How a start travels to install (ADR 0006, the run page): beside the
//! spec, by value, never in it. A `ToolStart` names the tool tree of the
//! registered service it was chosen by and who asked for it; install writes
//! the tool mark from it (install/tool_finish.rs). A `LocalSignHolder`
//! names the spawn site that installs the process with LocalSign; install
//! records its kind (the hold page). `toolchains` marks the vfs capsule the
//! kernel spawns as the reader of the toolchain bundles (adr/0024). Neither
//! type is `Clone` or `Copy`, so one start marks one process.

use crate::fs::vfs_capsule::ToolchainReader;
use crate::security::local_build::start_rule::StartedBy;
use crate::security::local_build::tool_trees::ToolTree;
use crate::userspace::sign_holder::LocalSignHolder;

/// What a spawn starts beside its spec: a tool, the holder of its spawn
/// site, or nothing more.
pub(crate) struct Start {
    pub tool: Option<ToolStart>,
    pub holder: Option<LocalSignHolder>,
    /// The process reads the toolchain bundles: a token only
    /// `spawn_vfs_capsule` can make, the mark written before the pid first
    /// runs.
    pub toolchains: Option<ToolchainReader>,
}

/// A start of a registered tool: the tree of its service name, and who
/// asked for it.
pub(crate) struct ToolStart {
    pub tree: &'static ToolTree,
    pub started_by: StartedBy,
}

/// Whether a start agrees with `tree`, the tool tree of the signed
/// namespace the spawn verified: a `ToolStart` only for that same tree.
pub(crate) fn agrees(tool: Option<&ToolStart>, tree: Option<&ToolTree>) -> bool {
    match tool {
        None => true,
        Some(t) => tree.is_some_and(|tree| tree == t.tree),
    }
}
