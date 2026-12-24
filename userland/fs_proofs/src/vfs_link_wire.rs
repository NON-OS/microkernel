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

//! The link handlers, the link pass of dispatch and the following of a
//! link, mounted in the module
//! shape they compile against in the capsule (`super::path`, `super::util`,
//! `super::fs_gate::named`, `super::handlers::path`), with their tests.

pub(crate) use crate::vfs_path as path;
pub(crate) use crate::vfs_util as util;
// The siblings caller_root.rs names, as fs_gate holds them.
use crate::server::{reach, rooted};
mod fs_gate {
    pub(crate) use crate::server::paths::named;
}
mod handlers {
    pub(crate) use crate::vfs_path as path;
}
#[path = "../../capsule_vfs/src/server/admit.rs"]
mod admit;
#[path = "vfs_link_admit_tests.rs"]
mod admit_tests;
#[path = "../../capsule_vfs/src/server/fs_gate/caller_root.rs"]
pub(crate) mod caller_root;
#[path = "vfs_link_follow_tests.rs"]
mod follow_tests;
// The four gates, run by the same admit as the link pass.
#[path = "vfs_gates_wire.rs"]
mod gates_wire;
#[path = "vfs_link_led_tests.rs"]
mod led_tests;
#[path = "../../capsule_vfs/src/server/link_follow.rs"]
mod link_follow;
#[path = "../../capsule_vfs/src/server/link_rules.rs"]
mod link_rules;
#[path = "../../capsule_vfs/src/server/link_walk.rs"]
mod link_walk;
#[path = "../../capsule_vfs/src/server/handlers/links.rs"]
mod links;
#[path = "vfs_link_maker_tests.rs"]
mod maker_tests;
#[path = "vfs_link_order_tests.rs"]
mod order_tests;
#[path = "vfs_rooted_link_follow_tests.rs"]
mod rooted_link_follow_tests;
#[path = "vfs_rooted_link_gate_tests.rs"]
mod rooted_link_gate_tests;
#[path = "vfs_rooted_link_handler_tests.rs"]
mod rooted_link_handler_tests;
#[path = "vfs_rooted_link_kernel_tests.rs"]
mod rooted_link_kernel_tests;
#[path = "vfs_rooted_link_meet_tests.rs"]
mod rooted_link_meet_tests;
#[path = "vfs_rooted_link_one_root_tests.rs"]
mod rooted_link_one_root_tests;
#[path = "vfs_rooted_link_open_tests.rs"]
mod rooted_link_open_tests;
#[path = "vfs_rooted_link_shut_tests.rs"]
mod rooted_link_shut_tests;
#[path = "vfs_rooted_link_use_tests.rs"]
mod rooted_link_use_tests;
#[path = "../../capsule_vfs/src/server/handlers/settimes.rs"]
mod settimes;
#[path = "vfs_link_wire_tests.rs"]
mod tests;
#[path = "vfs_link_times_kept_tests.rs"]
mod times_kept_tests;
#[path = "vfs_link_times_refusal_tests.rs"]
mod times_refusal_tests;
#[path = "vfs_link_times_tests.rs"]
mod times_tests;
