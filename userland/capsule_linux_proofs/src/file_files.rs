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

/*
 * The files of the file view and the family listing, at the crate root where
 * their `crate::` paths look for them: families, roots, models, dirents.
 */
#[path = "../../../src/userspace/capsule_linux/family.rs"]
pub mod listing_family;

#[path = "../../capsule_linux/src/linux/file/family.rs"]
pub mod family;

/* What a refused SERVE_ONE listen is answered and said as. */
#[path = "../../capsule_linux/src/linux/net/serve_one/refusal.rs"]
pub mod serve_refusal;

/* Where a terminal name the tree of another family holds is said to be. */
#[path = "../../capsule_linux/src/linux/terminal_launch/elsewhere.rs"]
pub mod terminal_elsewhere;

#[path = "../../capsule_linux/src/linux/file/owner/chown_rule.rs"]
pub mod chown_rule;

/* The pin of a program, hashed a window at a time (`hash_windows_tests`). */
#[path = "../../capsule_linux/src/linux/file/hash_windows.rs"]
pub mod hash_windows;
#[path = "../../capsule_linux/src/linux/file/dev_metrics_parse.rs"]
pub mod metrics_parse;

/* The models/ name rule, mounted beside the pinned table it reads. */
pub use models::name as model_name;
#[path = "../../capsule_linux/src/linux/file/resolve.rs"]
pub mod resolve;
#[path = "../../capsule_linux/src/linux/file/root.rs"]
pub mod root;
#[path = "../../capsule_linux/src/linux/file/root_write.rs"]
pub mod root_write;
#[path = "../../capsule_linux/src/linux/file/models/stat_size.rs"]
pub mod stat_size;

/* What the `linux` command says when the store has nothing (`store_why_tests`). */
#[path = "../../capsule_linux/src/linux/file/dir_children.rs"]
pub mod dir_children;
#[path = "../../capsule_linux/src/linux/file/dirent.rs"]
pub mod dirent;
#[path = "../../capsule_linux/src/linux/file/dirent_old.rs"]
pub mod dirent_old;
#[path = "../../capsule_linux/src/linux/file/meta/statbuf/mod.rs"]
pub mod statbuf;
#[path = "../../capsule_linux/src/linux/store_why.rs"]
pub mod store_why;
