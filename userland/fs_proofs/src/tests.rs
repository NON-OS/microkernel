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

//! The host tests of the pure filesystem logic, one module each. They live
//! beside lib.rs and are mounted here so lib.rs only declares the crate.

#[path = "blk_contents_tests.rs"]
mod blk_contents_tests;
#[path = "blk_word_tests.rs"]
mod blk_word_tests;
#[path = "desktop_tests.rs"]
mod desktop_tests;
#[path = "dirstat_wire_tests.rs"]
mod dirstat_wire_tests;
#[path = "favorites_tests.rs"]
mod favorites_tests;
#[path = "files_tests.rs"]
mod files_tests;
#[path = "fm_big_dir_tests.rs"]
mod fm_big_dir_tests;
#[path = "fm_paste_tests.rs"]
mod fm_paste_tests;
#[path = "fm_tests.rs"]
mod fm_tests;
#[path = "fm_text_tests.rs"]
mod fm_text_tests;
#[path = "fm_trail_tests.rs"]
mod fm_trail_tests;
#[path = "fm_wheel_tests.rs"]
mod fm_wheel_tests;
#[path = "fmt_tests.rs"]
mod fmt_tests;
#[path = "fuzz_tests.rs"]
mod fuzz_tests;
#[path = "journal_tests.rs"]
mod journal_tests;
#[path = "journal_touch_wire_tests.rs"]
mod journal_touch_wire_tests;
#[path = "journal_wire_tests.rs"]
mod journal_wire_tests;
#[path = "vfs_link_gate_tests.rs"]
mod link_gate_tests;
#[path = "vfs_link_stage_tests.rs"]
mod link_stage_tests;
#[path = "vfs_link_tests.rs"]
mod link_tests;
#[path = "vfs_link_tree_tests.rs"]
mod link_tree_tests;
#[path = "vfs_link_wire.rs"]
pub(crate) mod link_wire;
#[path = "listing_tests.rs"]
mod listing_tests;
#[path = "net_tests.rs"]
mod net_tests;
#[path = "open_with_tests.rs"]
mod open_with_tests;
#[path = "prefs_tests.rs"]
mod prefs_tests;
#[path = "protocol_tests.rs"]
mod protocol_tests;
#[path = "../../capsule_vfs/src/server/reap.rs"]
mod reap;
#[path = "recents_tests.rs"]
mod recents_tests;
#[path = "vfs_rooted_link_budget_tests.rs"]
mod rooted_link_budget_tests;
#[path = "vfs_rooted_link_list_tests.rs"]
mod rooted_link_list_tests;
#[path = "vfs_rooted_link_move_tests.rs"]
mod rooted_link_move_tests;
#[path = "vfs_rooted_link_store_tests.rs"]
mod rooted_link_store_tests;
#[path = "vfs_rooted_link_sweep_tests.rs"]
mod rooted_link_sweep_tests;
#[path = "search_limit_tests.rs"]
mod search_limit_tests;
#[path = "search_page_tests.rs"]
mod search_page_tests;
#[path = "search_tests.rs"]
mod search_tests;
#[path = "search_wire_tests.rs"]
mod search_wire_tests;
#[path = "sidecar_tests.rs"]
mod sidecar_tests;
#[path = "store_lock_tests.rs"]
mod store_lock_tests;
#[path = "store_owner_tests.rs"]
mod store_owner_tests;
#[path = "store_patch_tests.rs"]
mod store_patch_tests;
#[path = "store_read_bounds_tests.rs"]
mod store_read_bounds_tests;
#[path = "store_replace_tests.rs"]
mod store_replace_tests;
#[path = "store_tests/mod.rs"]
mod store_tests;
#[path = "store_times_tests.rs"]
mod store_times_tests;
#[path = "tags_blob_tests.rs"]
mod tags_blob_tests;
#[path = "tags_tests.rs"]
mod tags_tests;
#[path = "util_tests.rs"]
mod util_tests;
#[path = "vfs_bundles_tests/mod.rs"]
pub(crate) mod vfs_bundles_tests;
#[path = "vfs_close_last_tests.rs"]
mod vfs_close_last_tests;
#[path = "vfs_fd_gen_tests.rs"]
mod vfs_fd_gen_tests;
#[path = "vfs_fd_share_tests.rs"]
mod vfs_fd_share_tests;
#[path = "vfs_gate_tests.rs"]
pub(crate) mod vfs_gate_tests;
#[path = "vfs_own_toolchain_tests.rs"]
mod vfs_own_toolchain_tests;
#[path = "vfs_path_tests.rs"]
mod vfs_path_tests;
#[path = "vfs_persist_said_tests.rs"]
mod vfs_persist_said_tests;
#[path = "vfs_private_reap_tests.rs"]
mod vfs_private_reap_tests;
