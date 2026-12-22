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

//! The production functions lib.rs includes, as the public API of this crate, so
//! they are exercised as API and not flagged unused outside the test build.

use alloc::string::String;
use alloc::vec::Vec;

// Real capsule source under test, included verbatim.
#[path = "../../capsule_file_manager/src/fm/fmt_time.rs"]
mod fmt_time_src;
#[path = "../../capsule_file_manager/src/fm/human_size.rs"]
mod human_size_src;
// The desktop direct-child classifier: the logic that keeps only top-level
// entries on the desktop and drops nested paths. Included from the shell capsule
// so the proof pins the real function, not a copy.
#[path = "../../capsule_desktop_shell/src/vfs_client/classify.rs"]
mod desktop_classify;
// The framing walk over a LIST reply, which reads bytes the vfs service sent.
// Included from the shell capsule so the bounds-safety proof pins the real code.
#[path = "../../capsule_desktop_shell/src/vfs_client/walk.rs"]
mod desktop_walk_src;

pub use fmt_time_src::fmt_time;
pub use human_size_src::human_size;

// Public surface for the attestation helpers so they are exercised as API.
pub fn split_caller(payload: &[u8], sender_pid: u32) -> Result<(u32, &[u8]), i32> {
    crate::vfs_util::split_caller(payload, sender_pid)
}
pub fn map_blk_err(err: crate::blk::error::BlkError) -> i32 {
    crate::vfs_util::map_blk_err(err)
}
pub fn map_store_err(err: crate::store::StoreError) -> i32 {
    crate::vfs_util::map_store_err(err)
}

// Public surface so the included production functions are part of this crate
// API and exercised as such, not flagged unused outside the test build.
pub fn normalize(path: &str) -> Option<String> {
    crate::vfs_path::normalize(path)
}
pub fn normalize_to_buffer(src: &[u8], out: &mut [u8]) -> usize {
    crate::vfs_path::normalize_to_buffer(src, out)
}
pub fn is_read_only(path: &str) -> bool {
    crate::vfs_path::is_read_only(path)
}
pub fn encloses_read_only(path: &str) -> bool {
    crate::vfs_path::encloses_read_only(path)
}
pub fn never_staged(name: &str) -> bool {
    crate::vfs_path::never_staged(name)
}

pub fn desktop_child(prefix: &str, raw: &str) -> Option<(String, bool)> {
    desktop_classify::classify(prefix, raw)
}

pub fn desktop_walk(rx: &[u8], start: usize, end: usize) -> Vec<(String, bool)> {
    desktop_walk_src::walk(rx, start, end, |raw| desktop_classify::classify("/", raw))
}
