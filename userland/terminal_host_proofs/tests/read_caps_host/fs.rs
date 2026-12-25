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
//! cd, rm, cp, mv and ls.

#[path = "../../../capsule_terminal/src/command/builtin/fs/caller.rs"]
mod caller;
#[path = "../../../capsule_terminal/src/command/builtin/fs/cat.rs"]
pub mod cat;
#[path = "../../../capsule_terminal/src/command/builtin/fs/cd.rs"]
pub mod cd;
#[path = "../../../capsule_terminal/src/command/builtin/fs/cp.rs"]
pub mod cp;
#[path = "../../../capsule_terminal/src/command/builtin/fs/fs_said.rs"]
mod fs_said;
#[path = "../../../capsule_terminal/src/command/builtin/fs/mv.rs"]
pub mod mv;
#[path = "../../../capsule_terminal/src/command/builtin/fs/read_file.rs"]
mod read_file;
#[path = "../../../capsule_terminal/src/command/builtin/fs/rm.rs"]
pub mod rm;

#[path = "../../../capsule_terminal/src/command/builtin/fs"]
mod ls_files {
    pub mod ls;
    mod ls_date;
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

#[path = "fs_tests.rs"]
mod fs_tests;
#[path = "names_tests.rs"]
mod names_tests;
#[path = "said_tests.rs"]
mod said_tests;

pub(super) use caller::{abspath, pid};
