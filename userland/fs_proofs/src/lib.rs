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

// /pkg, the package drive mount, from the capsule source over the shim read.
#[path = "../../capsule_vfs/src/pkg/mod.rs"]
pub mod vfs_pkg;

// /toolchains, the toolchain bundles, from the capsule source over the shim calls.
#[path = "../../capsule_vfs/src/bundles/mod.rs"]
pub mod vfs_bundles;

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
pub use vfs_bundles as bundles;
pub use vfs_pkg as pkg;
pub use vfs_protocol as protocol;
pub use vfs_store as store;

// Caller attestation and errno mapping, from the vfs request handlers.
#[path = "../../capsule_vfs/src/server/handlers/util.rs"]
mod vfs_util;

// The host tests, one module each (tests.rs).
#[cfg(test)]
mod tests;
#[cfg(test)]
mod vfs_budget_tests;
#[cfg(test)]
mod vfs_bundles_tests;
#[cfg(test)]
mod vfs_pkg_tests;
// The production reply encoders, in the module shape they resolve, also `crate::server`.
#[cfg(test)]
mod vfs_handlers;
#[cfg(test)]
use vfs_handlers as server;

// The included production functions as the API of this crate (surface.rs).
mod surface;
pub use surface::{
    desktop_child, desktop_walk, encloses_read_only, fmt_time, human_size, is_read_only,
    map_blk_err, map_store_err, never_staged, normalize, normalize_to_buffer, split_caller,
};

#[cfg(test)]
mod blk_pci_tests;
#[cfg(test)]
mod blk_span_tests;
#[cfg(test)]
pub mod blk_wire;
#[cfg(test)]
mod files_fixture;
#[cfg(test)]
mod stream_hash;

// The kernel directory-record layout: entry offsets, name matching, chaining.
pub mod blockfs_dir;
#[cfg(test)]
mod blockfs_ring;

// The byte helpers of the kernel both blockfs layers read and write through. Each file
// is mounted once, here at the root, because the kernel declares its function
// `pub(super)`: from the root that reaches the directory layout and the index trees alike.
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

// capsule_ramfs through its request handlers: the sizes a caller can make it
// hold, and any request at all.
#[cfg(test)]
mod ramfs;
