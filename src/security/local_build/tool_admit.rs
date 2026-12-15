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

//! Step 1 of the tool form of `MkProcSpawn` (ADR 0006, the route page), in
//! its order, before the hold: the live children of the tool, EAGAIN; the
//! asked caps within `LOCAL_CEILING` and the caller, EPERM; the asked root
//! strictly below the child tree of the run of the caller (child_root.rs),
//! EINVAL. The root is read only once the first two pass. Pure: the kernel
//! reads (proc_spawn/tool.rs, from_vfs/load/tool_child.rs) are given to it.

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;

use super::child_root::run_and_root;
use super::rules::local_admit;

/// The Linux errnos of step 1 (syscall/microkernel/errnos.rs).
pub const EPERM: i64 = -1;
pub const EAGAIN: i64 = -11;
pub const EINVAL: i64 = -22;

/// The most bytes copied before the hold: a root, and a name on a named start.
pub const UNHELD_MAX: u32 = 4096 + 32;

/// What step 1 admits: the caps asked, the normalized run of the caller
/// the root was held below, and the normalized root of the child.
#[derive(Debug, PartialEq, Eq)]
pub struct First {
    pub caps: u64,
    pub run: String,
    pub root: String,
}

/// Step 1. `over_limit` is the live children or the depth of the tool
/// past its allowance; `held` the caps of the caller; `run` its file root;
/// `root_len` the length of the asked root, which `read_root` copies.
/// Each answer stops the rest, and `read_root` runs only past the caps.
pub fn step_one(
    over_limit: bool,
    requested: u64,
    held: u64,
    run: Option<&str>,
    root_len: u32,
    read_root: impl FnOnce() -> Result<Vec<u8>, i64>,
) -> Result<First, i64> {
    if over_limit {
        return Err(EAGAIN);
    }
    let caps = local_admit(true, requested, held).map_err(|_| EPERM)?;
    // The one copy made before the hold is bounded here, whatever the form
    // word allows.
    if root_len == 0 || root_len > UNHELD_MAX {
        return Err(EINVAL);
    }
    let asked = read_root()?;
    let (run, root) = run_and_root(run, &asked).ok_or(EINVAL)?;
    Ok(First { caps, run, root })
}
