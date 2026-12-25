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

//! The fs builtins over the stand-in vfs: the real caller, slurp and cat,
//! cd, rm, cp, mv, ls, grep, find, tree, stat, head, tail and wc.

#[path = "../../../capsule_terminal/src/command/builtin/fs/caller.rs"]
mod caller;
#[path = "../../../capsule_terminal/src/command/builtin/fs/cat.rs"]
pub mod cat;
#[path = "../../../capsule_terminal/src/command/builtin/fs/cd.rs"]
pub mod cd;
#[path = "../../../capsule_terminal/src/command/builtin/fs/cp.rs"]
pub mod cp;
#[path = "../../../capsule_terminal/src/command/builtin/fs/find.rs"]
pub mod find;
#[path = "../../../capsule_terminal/src/command/builtin/fs/fs_said.rs"]
mod fs_said;
#[path = "../../../capsule_terminal/src/command/builtin/fs/glob.rs"]
mod glob;
#[path = "../../../capsule_terminal/src/command/builtin/fs/grep.rs"]
pub mod grep;
#[path = "../../../capsule_terminal/src/command/builtin/fs/grep_match.rs"]
mod grep_match;
#[path = "../../../capsule_terminal/src/command/builtin/fs/grep_paint.rs"]
mod grep_paint;
#[path = "../../../capsule_terminal/src/command/builtin/fs/grep_scan.rs"]
mod grep_scan;
#[path = "../../../capsule_terminal/src/command/builtin/fs/head.rs"]
pub mod head;
#[path = "../../../capsule_terminal/src/command/builtin/fs/mv.rs"]
pub mod mv;
#[path = "../../../capsule_terminal/src/command/builtin/fs/read_file.rs"]
mod read_file;
#[path = "../../../capsule_terminal/src/command/builtin/fs/rm.rs"]
pub mod rm;
#[path = "../../../capsule_terminal/src/command/builtin/fs/stat.rs"]
pub mod stat;
#[path = "../../../capsule_terminal/src/command/builtin/fs/tail.rs"]
pub mod tail;
#[path = "../../../capsule_terminal/src/command/builtin/fs/tree.rs"]
pub mod tree;
#[path = "../../../capsule_terminal/src/command/builtin/fs/tree_render.rs"]
pub mod tree_render;
#[path = "../../../capsule_terminal/src/command/builtin/fs/wc.rs"]
pub mod wc;

#[path = "../../../capsule_terminal/src/command/builtin/fs"]
mod ls_files {
    pub mod ls;
    pub mod ls_date;
    mod ls_dots;
    mod ls_emit;
    mod ls_flags;
    mod ls_list;
    mod ls_long;
    mod ls_meta;
    mod ls_missing;
    mod ls_num;
    mod ls_order;
    mod ls_total;

    use super::{abspath, fs_said, pid};
}
pub use ls_files::ls::ls;
use ls_files::ls_date;

#[path = "fs_tests.rs"]
mod fs_tests;
#[path = "names_more_tests.rs"]
mod names_more_tests;
#[path = "names_tests.rs"]
mod names_tests;
#[path = "said_tests.rs"]
mod said_tests;

pub(super) use caller::{abspath, pid};
