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

//! The filesystem a guest sees: every file, directory, device and made-tree call.

/* The filesystem a guest sees. */

mod at;
mod calls;
mod clamp;
pub(super) mod close;
pub(super) mod cstr;
mod dev;
mod dev_io;
mod dev_metrics;
pub mod dev_metrics_parse;
mod dev_stat;
pub mod dev_steps;
mod dir;
mod dir_children;
mod dirent;
mod dirent_old;
mod dirents;
mod dirops;
mod epoll;
mod epoll_arm;
mod epoll_ready;
mod epoll_rules;
mod epoll_wait;
mod eventfd;
mod exports;
pub mod family;
pub mod flags;
mod fsync;
mod hash_windows;
mod held;
mod kept_view;
mod link;
mod locks;
mod made;
mod memfd;
mod memfd_map;
mod meta;
mod mknod;
pub mod models;
mod open;
mod owner;
mod path;
mod pread;
mod private;
mod read;
mod regular;
mod rename;
mod resolve;
mod root;
mod root_write;
mod seek;
mod shared_read;
mod slot;
mod store;
mod store_found;
mod store_name;
mod sync_range;
mod system;
mod timerfd;
mod user;
mod walk;
mod write;
mod xattrs;

pub use exports::*;
