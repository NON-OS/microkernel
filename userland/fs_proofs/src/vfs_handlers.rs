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

// The reply encoders under test resolve `super::util` and `super::path`, so
// including them at the crate root leaves those paths dangling. Declaring the
// two support modules as siblings here gives the real handler sources the
// module shape they compile against inside the capsule, which lets the wire
// proofs call the production encoder instead of a copy of it. They are the
// crate the includes of root, named again, so each source is compiled once.

pub(crate) use crate::vfs_path::{self as path, never_staged};
pub(crate) use crate::vfs_util as util;

#[path = "../../capsule_vfs/src/server/handlers/dirstat.rs"]
pub mod dirstat;
#[path = "../../capsule_vfs/src/server/generation.rs"]
pub mod generation;
#[path = "../../capsule_vfs/src/server/handlers/journal.rs"]
pub mod journal;
#[path = "../../capsule_vfs/src/server/handlers/list.rs"]
pub mod list;
#[path = "../../capsule_vfs/src/server/handlers/mkdir.rs"]
pub mod mkdir;
// The persist of a file: refused in a tool tree, and on an amnesic boot.
#[path = "../../capsule_vfs/src/server/handlers/full_said.rs"]
pub mod full_said;
#[path = "../../capsule_vfs/src/server/handlers/persist_gate.rs"]
pub mod persist_gate;
#[path = "../../capsule_vfs/src/server/handlers/persist_rule.rs"]
pub mod persist_rule;
#[path = "../../capsule_vfs/src/server/handlers/persist_said.rs"]
pub mod persist_said;
#[path = "../../capsule_vfs/src/server/handlers/persist_said_rule.rs"]
pub mod persist_said_rule;
#[path = "../../capsule_vfs/src/server/handlers/positioned.rs"]
pub mod positioned;
#[path = "../../capsule_vfs/src/server/handlers/read.rs"]
pub mod read;
#[path = "../../capsule_vfs/src/server/handlers/search.rs"]
pub mod search;
#[path = "../../capsule_vfs/src/server/handlers/stat.rs"]
pub mod stat;
#[path = "../../capsule_vfs/src/server/handlers/store_forget.rs"]
pub mod store_forget;
#[path = "../../capsule_vfs/src/server/handlers/store_kept.rs"]
pub mod store_kept;
#[path = "../../capsule_vfs/src/server/handlers/store_persist.rs"]
pub mod store_persist;

// The guard the two handlers ask, and the request gate built on it.
#[path = "../../capsule_vfs/src/server/fs_gate/guard.rs"]
pub mod guard;
#[cfg(test)]
#[path = "vfs_guard_more_tests.rs"]
mod guard_more_tests;
#[cfg(test)]
#[path = "vfs_guard_tests.rs"]
mod guard_tests;
#[cfg(test)]
#[path = "vfs_list_tree_tests.rs"]
mod list_tree_tests;
#[cfg(test)]
#[path = "vfs_market_tree_tests.rs"]
mod market_tree_tests;
#[cfg(test)]
#[path = "vfs_oracle_tests.rs"]
mod oracle_tests;
#[path = "../../capsule_vfs/src/server/fs_gate/owned.rs"]
pub mod owned;
#[cfg(test)]
#[path = "vfs_owned_tests.rs"]
mod owned_tests;
#[path = "../../capsule_vfs/src/server/fs_gate/paths.rs"]
pub mod paths;
#[path = "../../capsule_vfs/src/server/fs_gate/reach.rs"]
pub mod reach;
// /toolchains, served read only.
#[path = "../../capsule_vfs/src/server/fs_gate/read_only.rs"]
pub mod read_only;
#[cfg(test)]
#[path = "vfs_read_only_tests.rs"]
mod read_only_tests;
#[cfg(test)]
#[path = "vfs_usage_seen_tests.rs"]
mod usage_seen_tests;
// What a caller held to a file root reaches (those of a local build).
#[path = "../../capsule_vfs/src/server/fs_gate/rooted.rs"]
pub mod rooted;
#[cfg(test)]
#[path = "vfs_rooted_tests.rs"]
mod rooted_tests;
// The start of a tool run: the ended runs of its tree removed first.
#[cfg(test)]
#[path = "vfs_run_handler_tests.rs"]
mod run_handler_tests;
#[cfg(test)]
#[path = "vfs_run_name_tests.rs"]
mod run_name_tests;
#[cfg(test)]
#[path = "vfs_run_reclaim_tests.rs"]
mod run_reclaim_tests;
#[path = "../../capsule_vfs/src/server/fs_gate/run_start.rs"]
pub mod run_start;
// The capsule path mkdir.rs names it by, `crate::server::fs_gate::run_start`.
pub(crate) mod fs_gate {
    pub(crate) use super::run_start;
}
#[path = "../../capsule_vfs/src/server/fs_gate/scope.rs"]
pub mod scope;
// The third tool tree, /tmp/go: its runs, and /tmp/gox beside it.
#[cfg(test)]
#[path = "vfs_go_tree_tests.rs"]
mod go_tree_tests;
// Who reaches a tool tree: the root of the caller, never a name it holds.
#[path = "../../capsule_vfs/src/server/fs_gate/tool_tree.rs"]
pub mod tool_tree;
#[cfg(test)]
#[path = "vfs_tool_tree_glue_tests.rs"]
mod tool_tree_glue_tests;
#[cfg(test)]
#[path = "vfs_tool_tree_tests.rs"]
mod tool_tree_tests;
