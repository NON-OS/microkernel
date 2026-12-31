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

// The logic of the vfs store from the capsule source (#[path]), a host clock and own fixtures.
#[path = "../../../capsule_vfs/src/store/fdtable/budget.rs"]
mod budget;
#[allow(dead_code)]
#[path = "../../../capsule_vfs/src/store/fdtable/budget_size.rs"]
pub(crate) mod budget_size;
#[path = "../../../capsule_vfs/src/store/fdtable/caller_root.rs"]
mod caller_root;
#[path = "../../../capsule_vfs/src/store/fdtable/children.rs"]
mod children;
#[path = "../../../capsule_vfs/src/store/fdtable/chmod.rs"]
mod chmod;
#[path = "../../../capsule_vfs/src/store/fdtable/close.rs"]
mod close;
#[path = "../../../capsule_vfs/src/store/fdtable/close_last.rs"]
mod close_last;
#[path = "../../../capsule_vfs/src/store/fdtable/copy.rs"]
mod copy;
#[path = "../../../capsule_vfs/src/store/fdtable/dirstat.rs"]
mod dirstat;
#[path = "../../../capsule_vfs/src/store/fdtable/fd_gen.rs"]
mod fd_gen;
#[path = "../../../capsule_vfs/src/store/fdtable/grow.rs"]
mod grow;
#[path = "../../../capsule_vfs/src/store/guarded.rs"]
pub mod guarded;
#[path = "../../../capsule_vfs/src/store/fdtable/held.rs"]
mod held;
#[path = "../../../capsule_vfs/src/store/fdtable/ino.rs"]
mod ino;
#[path = "../../../capsule_vfs/src/store/fdtable/install.rs"]
mod install;
#[path = "../../../capsule_vfs/src/store/fdtable/journal.rs"]
mod journal;
#[path = "../../../capsule_vfs/src/store/fdtable/kept.rs"]
mod kept;
#[path = "../../../capsule_vfs/src/store/fdtable/link_moves.rs"]
mod link_moves;
#[path = "../../../capsule_vfs/src/store/fdtable/links.rs"]
mod links;
#[path = "../../../capsule_vfs/src/store/fdtable/liveness.rs"]
mod liveness;
#[path = "../../../capsule_vfs/src/store/fdtable/lock.rs"]
mod lock;
#[path = "../../../capsule_vfs/src/store/fdtable/lookup.rs"]
mod lookup;
#[path = "../../../capsule_vfs/src/store/fdtable/mkdir.rs"]
mod mkdir;
#[path = "../../../capsule_vfs/src/store/fdtable/new.rs"]
mod new;
#[path = "../../../capsule_vfs/src/store/fdtable/open.rs"]
mod open;
#[path = "../../../capsule_vfs/src/store/fdtable/open_mode.rs"]
mod open_mode;
#[path = "../../../capsule_vfs/src/store/owned/mod.rs"]
pub mod owned;
#[cfg(test)]
#[path = "../../../capsule_vfs/src/store/fdtable/packages.rs"]
mod packages;
#[path = "../../../capsule_vfs/src/store/fdtable/persist.rs"]
mod persist;
#[path = "../../../capsule_vfs/src/store/fdtable/positioned.rs"]
mod positioned;
#[path = "../../../capsule_vfs/src/store/fdtable/query.rs"]
mod query;
#[path = "../../../capsule_vfs/src/store/fdtable/read.rs"]
mod read;
#[path = "../../../capsule_vfs/src/store/fdtable/reap.rs"]
mod reap;
#[path = "../../../capsule_vfs/src/store/fdtable/rename.rs"]
mod rename;
#[path = "../../../capsule_vfs/src/store/fdtable/rename_rule.rs"]
mod rename_rule;
#[path = "../../../capsule_vfs/src/store/fdtable/rmdir.rs"]
mod rmdir;
#[path = "../../../capsule_vfs/src/store/fdtable/rooted/mod.rs"]
pub mod rooted;
#[path = "../../../capsule_vfs/src/store/fdtable/search.rs"]
mod search;
#[path = "../../../capsule_vfs/src/store/fdtable/search_page.rs"]
pub mod search_page;
#[path = "../../../capsule_vfs/src/store/fdtable/seek.rs"]
mod seek;
#[path = "../../../capsule_vfs/src/store/fdtable/shown.rs"]
mod shown;
#[path = "../../../capsule_vfs/src/store/fdtable/store_error.rs"]
mod store_error;
#[path = "../../../capsule_vfs/src/store/fdtable/streamed.rs"]
mod streamed;
mod time;
#[path = "../../../capsule_vfs/src/store/fdtable/times.rs"]
mod times;
#[path = "../../../capsule_vfs/src/store/toolchains.rs"]
pub mod toolchains;
#[path = "../../../capsule_vfs/src/store/fdtable/truncate.rs"]
mod truncate;
#[path = "../../../capsule_vfs/src/store/fdtable/types.rs"]
mod types;
#[cfg(test)]
pub(crate) mod unit_tests;
#[path = "../../../capsule_vfs/src/store/fdtable/unlink.rs"]
mod unlink;
#[path = "../../../capsule_vfs/src/store/fdtable/usage.rs"]
pub mod usage;
#[path = "../../../capsule_vfs/src/store/fdtable/write.rs"]
mod write;
#[path = "../../../capsule_vfs/src/store/fdtable/zeroize.rs"]
mod zeroize;

pub use budget::{owner_share, DATA_BYTES_MAX, NAMES_PER_OWNER};
pub use caller_root::{CallerRoot, OneRoot};
pub use lock::{conflicts, Lock};
pub use open_mode::OpenMode;
pub use rooted::{sweep::REAP_GAP_MS, Stamp};
pub use times::{relatime_due, Times};
pub use types::{SeekWhence, Store, StoreError, PER_OWNER_FDS};
pub use usage::FULL_STEP;
