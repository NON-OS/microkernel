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

//! The process core: the control block and its table, credentials,
//! arguments, CPU time and the process API.

pub mod api;
mod argv;
pub mod argv_bound;
pub mod argv_text;
pub(crate) mod copy_mark;
pub mod cpu_time;
pub(crate) mod ending;
mod entered;
pub mod guard_fault;
pub mod inbox_name;
mod inbox_name_str;
pub mod init;
pub(crate) mod installing;
mod local_build;
pub mod pcb;
pub mod pcb_hold;
pub mod pcb_mapped;
mod pcb_memory_share;
mod pcb_ops;
mod pcb_read;
mod pcb_reserve_unmapped;
mod pcb_vmas;
pub(crate) mod spawn_tier;
pub mod start_env;
mod start_header;
pub mod suspend;
pub mod table;
pub mod thread_group;
pub mod thread_label;
pub mod tool_mark;
pub mod types;

pub use api::*;
pub use argv::set_argv;
pub use local_build::{
    current_is_local_build, file_root, ipc_peers_of, is_local_build, mark_local_build,
    set_ipc_peers,
};
pub use pcb::ProcessControlBlock;
pub use suspend::*;
pub use table::*;
pub use thread_group::ThreadGroup;
pub use thread_label::ThreadLabel;
pub use tool_mark::{
    current_is_rooted, mark_tool_namespace, rooted, sign_holder, started_by, tool, tool_namespace,
    tool_tree,
};
pub use types::*;
