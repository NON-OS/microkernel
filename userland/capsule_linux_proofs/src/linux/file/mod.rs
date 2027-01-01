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

//! dup3, epoll_create1 and memfd_create flags; the rules of the epoll, apart
//! from any descriptor; the span a punched hole zeroes; the mounts a hard
//! link may not cross; the lock table splitting and ceiling; the record
//! /proc keeps of each image; and the strings and paths read out of a
//! guest, with the errno each refusal is.

/* A dirfd and a name joined, as the *at calls and openat2 join them. */
#[path = "../../../../capsule_linux/src/linux/file/at.rs"]
pub mod at;
/* openat2 checks over the struct of a guest open_how and its walk. */
pub mod calls;
#[path = "../../../../capsule_linux/src/linux/file/calls/create_flags.rs"]
pub mod create_flags;
#[path = "../../../../capsule_linux/src/linux/file/cstr.rs"]
pub mod cstr;
#[path = "../../../../capsule_linux/src/linux/file/dev_steps.rs"]
pub mod dev_steps;
#[cfg(test)]
mod dev_steps_tests;
#[path = "../../../../capsule_linux/src/linux/file/calls/dup3_args.rs"]
pub mod dup3_args;
#[path = "../../../../capsule_linux/src/linux/file/epoll_rules/mod.rs"]
pub mod epoll_rules;
#[path = "../../../../capsule_linux/src/linux/file/dirops/dirs/parent_rule.rs"]
pub mod mkdir_parent;
#[cfg(test)]
mod mkdir_parent_tests;
/* What NONOS declares of the system: /proc/sys and uname read it. */
#[path = "../../../../capsule_linux/src/linux/file/system/declared/mod.rs"]
pub mod declared;
pub mod exe;
/* What exec tells that record about the image it built. */
#[path = "../../../../capsule_linux/src/linux/file/made/exe_image.rs"]
pub mod exe_image;
#[path = "../../../../capsule_linux/src/linux/file/flags.rs"]
pub mod flags;
/* The errno a directory open gives for a listing vfs refused, read from
 * the reason the vfs client names for its status. */
#[path = "../../../../capsule_linux/src/linux/file/store/list_fail.rs"]
pub mod list_fail;
#[cfg(test)]
mod list_fail_tests;
#[path = "../../../../app_skeleton/src/clients/vfs/errmsg.rs"]
pub mod vfs_errmsg;
#[cfg(test)]
mod vfs_read_refused_tests;
/* The extended attribute table setxattr and its siblings keep. */
#[path = "../../../../capsule_linux/src/linux/file/xattrs/xattr_table/mod.rs"]
pub mod xattr_table;
#[cfg(test)]
mod xattr_table_tests;
/* The times utimensat set, kept per path. */
#[path = "../../../../capsule_linux/src/linux/file/held/times.rs"]
pub mod held_times;
/* The family's file copies follow their names (held/cache/names.rs). */
pub mod held_cache;
pub mod link;
#[cfg(test)]
mod times_rename_tests;
/* /proc as it is made from the view of the family (file/made). */
pub mod made;
/* What /proc reads from behind a syscall: use of the machine, offsets. */
#[path = "host_cpu.rs"]
pub mod cpu;
mod host_held;
pub use host_held::desc;
pub use made::view::Proc;
pub mod lock;
#[path = "../../../../capsule_linux/src/linux/file/memfd_seal_rules.rs"]
pub mod memfd_seal_rules;
pub use made::proc::mounts;
/* What openat asks for, and the flags open and openat2 refuse. */
pub mod open;
#[cfg(test)]
mod open_tests;
pub mod pack;
#[path = "../../../../capsule_linux/src/linux/file/path.rs"]
pub mod path;
#[path = "../../../../capsule_linux/src/linux/file/calls/falloc/punch.rs"]
pub mod punch;
#[path = "../../../../capsule_linux/src/linux/file/open/shm_rule.rs"]
pub mod shm_rule;
/* A stored file mapped shared, served within the family (held/shared_maps). */
pub mod shared_maps;
pub mod store;

/* `..` meeting the root of a walk, which the capsule logs (file/clamp.rs) and
 * the walk tests and fuzz target count instead. */
pub mod clamp {
    use core::sync::atomic::{AtomicU32, Ordering};
    pub static CLAMPED: AtomicU32 = AtomicU32::new(0);
    pub fn note(_path: &[u8]) {
        CLAMPED.fetch_add(1, Ordering::Relaxed);
    }
}

/* The path walk as it ships, with the link lookup handed in (walk_core.rs). */
pub mod walk;

/* The family the name of a pack is in (pack/paths.rs), where the capsule keeps it. */
pub use crate::family;
pub use crate::resolve::{key, visible};
pub use store::{read as store_read, write as store_write};
