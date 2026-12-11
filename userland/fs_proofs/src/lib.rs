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

//! Host-runnable proofs for the pure filesystem logic. Each `#[path]` include
//! pulls in the real capsule source so the tests exercise production code, not
//! a copy of it. Run with `cargo test` from this directory.

extern crate alloc;

// The file-manager source imports `nonos_app_skeleton::sidecar`. Aliasing this
// crate to that name makes the included source resolve against the sidecar
// module below instead of needing the whole app_skeleton dependency.
extern crate self as nonos_app_skeleton;

// The shared wheel rule the file manager scrolls by, as
// `nonos_app_skeleton::scroll` through the alias above.
#[path = "../../app_skeleton/src/scroll.rs"]
pub mod scroll;

use alloc::string::String;

// Real capsule source under test, included verbatim.
#[path = "../../capsule_file_manager/src/fm/fmt_time.rs"]
mod fmt_time_src;
#[path = "../../capsule_file_manager/src/fm/human_size.rs"]
mod human_size_src;
#[path = "../../capsule_vfs/src/server/handlers/path/mod.rs"]
mod vfs_path;

// The real vfs store logic, assembled for the host with a clock shim.
pub mod vfs_store;

// Self-contained file-manager logic (listing parser, type classifier).
pub mod fm_logic;

// The app_skeleton key/value sidecar codec the file manager persists with.
pub mod sidecar;

// Real network wire parsers for untrusted-input coverage.
pub mod net;

// Machine-checked proof harnesses, compiled only under `cargo kani`.
#[cfg(kani)]
mod kani_proofs;

// The vfs wire protocol codec.
pub mod vfs_protocol;

// The block-layer error taxonomy the vfs handlers turn into errnos.
pub mod vfs_blk;

// The whole vfs block layer over a disk in memory: the boot load, appends,
// removals and the status word, end to end, with the power cut at will.
pub mod vfs_disk;

// Aliases so capsule source that uses crate-absolute paths (`crate::protocol`,
// `crate::store`, `crate::blk`) resolves when included here.
pub use vfs_blk as blk;
pub use vfs_protocol as protocol;
pub use vfs_store as store;

// Caller attestation and errno mapping, from the vfs request handlers.
#[path = "../../capsule_vfs/src/server/handlers/util.rs"]
mod vfs_util;

// The production reply encoders, with the module shape they resolve against.
#[cfg(test)]
mod vfs_handlers;

// Public surface for the attestation helpers so they are exercised as API.
pub fn split_caller(payload: &[u8], sender_pid: u32) -> Result<(u32, &[u8]), i32> {
    vfs_util::split_caller(payload, sender_pid)
}
pub fn map_blk_err(err: blk::error::BlkError) -> i32 {
    vfs_util::map_blk_err(err)
}
pub fn map_store_err(err: store::StoreError) -> i32 {
    vfs_util::map_store_err(err)
}

// Public surface so the included production functions are part of this crate
// API and exercised as such, not flagged unused outside the test build.
pub fn normalize(path: &str) -> Option<String> {
    vfs_path::normalize(path)
}
pub fn normalize_to_buffer(src: &[u8], out: &mut [u8]) -> usize {
    vfs_path::normalize_to_buffer(src, out)
}
pub fn is_read_only(path: &str) -> bool {
    vfs_path::is_read_only(path)
}
pub fn encloses_read_only(path: &str) -> bool {
    vfs_path::encloses_read_only(path)
}
pub use fmt_time_src::fmt_time;
pub use human_size_src::human_size;

// The desktop direct-child classifier: the logic that keeps only top-level
// entries on the desktop and drops nested paths. Included from the shell capsule
// so the proof pins the real function, not a copy.
#[path = "../../capsule_desktop_shell/src/vfs_client/classify.rs"]
mod desktop_classify;

pub fn desktop_child(prefix: &str, raw: &str) -> Option<(String, bool)> {
    desktop_classify::classify(prefix, raw)
}

// The framing walk over a LIST reply, which reads bytes the vfs service sent.
// Included from the shell capsule so the bounds-safety proof pins the real code.
#[path = "../../capsule_desktop_shell/src/vfs_client/walk.rs"]
mod desktop_walk_src;

pub fn desktop_walk(rx: &[u8], start: usize, end: usize) -> alloc::vec::Vec<(String, bool)> {
    desktop_walk_src::walk(rx, start, end, |raw| desktop_classify::classify("/", raw))
}

#[cfg(test)]
mod blk_contents_tests;
#[cfg(test)]
mod blk_pci_tests;
#[cfg(test)]
mod blk_span_tests;
#[cfg(test)]
pub mod blk_wire;
#[cfg(test)]
mod blk_word_tests;
#[cfg(test)]
mod desktop_tests;
#[cfg(test)]
mod dirstat_wire_tests;
#[cfg(test)]
mod favorites_tests;
#[cfg(test)]
mod files_fixture;
#[cfg(test)]
mod files_tests;
#[cfg(test)]
mod fm_paste_tests;
#[cfg(test)]
mod fm_tests;
#[cfg(test)]
mod fm_text_tests;
#[cfg(test)]
mod fm_trail_tests;
#[cfg(test)]
mod fm_wheel_tests;
#[cfg(test)]
mod fmt_tests;
#[cfg(test)]
mod fuzz_tests;
#[cfg(test)]
mod journal_tests;
#[cfg(test)]
mod journal_touch_wire_tests;
#[cfg(test)]
mod journal_wire_tests;
#[cfg(test)]
mod listing_tests;
#[cfg(test)]
mod net_tests;
#[cfg(test)]
mod open_with_tests;
#[cfg(test)]
mod prefs_tests;
#[cfg(test)]
mod protocol_tests;
#[cfg(test)]
mod recents_tests;
#[cfg(test)]
mod search_limit_tests;
#[cfg(test)]
mod search_tests;
#[cfg(test)]
mod search_wire_tests;
#[cfg(test)]
mod sidecar_tests;
#[cfg(test)]
mod store_owner_tests;
#[cfg(test)]
mod store_read_bounds_tests;
#[cfg(test)]
mod store_tests;
#[cfg(test)]
mod store_lock_tests;
#[cfg(test)]
mod store_times_tests;
#[cfg(test)]
mod stream_hash;
#[cfg(test)]
mod tags_blob_tests;
#[cfg(test)]
mod tags_tests;
#[cfg(test)]
mod util_tests;
#[cfg(test)]
mod vfs_budget_tests;
#[cfg(test)]
mod vfs_fd_share_tests;
#[cfg(test)]
mod vfs_gate_tests;
#[cfg(test)]
mod vfs_path_tests;
#[cfg(test)]
mod vfs_private_reap_tests;

// The kernel directory-record layout: entry offsets, name matching, chaining.
pub mod blockfs_dir;
#[cfg(test)]
mod blockfs_ring;

// The byte helpers of the kernel both blockfs layers read and write through. Each
// file is mounted once, here at the root, because the kernel declares its
// function `pub(super)`: from the root that reaches the directory layout and
// the index trees alike.
#[path = "../../../src/fs/blockfs/read_u64.rs"]
mod read_u64;
#[path = "../../../src/fs/blockfs/write_u32.rs"]
mod write_u32;
#[path = "../../../src/fs/blockfs/write_u64.rs"]
mod write_u64;

pub mod crypto;
// The file index trees of the kernel, `crate::fs::cryptoblock` its real sector constants.
#[cfg(test)]
mod blockfs_tree;
// The block reclaim of the kernel, walked over volumes laid out by its own code.
#[cfg(test)]
mod blockfs_reclaim;
// The disk plan parser of the kernel.
#[cfg(test)]
mod data_plan;
#[cfg(test)]
#[path = "blockfs_tree/fs_shim.rs"]
mod fs;

#[cfg(test)]
mod store_patch_tests;

// capsule_ramfs through its request handlers: the sizes a caller can make it
// hold, and any request at all.
#[cfg(test)]
mod ramfs;
#[cfg(test)]
mod store_replace_tests;
