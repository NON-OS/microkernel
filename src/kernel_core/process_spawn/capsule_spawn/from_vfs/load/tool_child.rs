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

//! The child of the tool form of `MkProcSpawn` (ADR 0006, the route page),
//! on a development kernel: the kernel reads the two steps ask
//! (security/local_build/tool_admit.rs, tool_again.rs), one measurement of
//! the one kernel copy of the image, the `[TOOL-START]` line, then the
//! start of a local build rooted at the root the second step held. The
//! place step 1 holds for the child (child_pending.rs) is kept past the
//! start. No tag is made or checked: the tool is the caller the start rule
//! admitted.

use alloc::string::String;
use alloc::vec::Vec;

use super::super::error::LoadError;
use super::child_place::Hold;
use super::local_child::{start_at, Cleared};
use super::local_proof::{developer, short, tool_refused};
use crate::kernel_core::process_spawn::capsule_spawn::AttestedParent;
use crate::process::stdio_route::Routes;
use crate::security::dev_roots::Authority;
use crate::security::local_build::start_check::check;
use crate::security::local_build::start_rule::Form;
use crate::security::local_build::tool_admit::{step_one, First, EAGAIN, EPERM};
use crate::security::local_build::tool_again::{step_two_why, tool_line, Live};
use crate::security::local_build::tool_trees::ToolTree;
use crate::security::local_build::{developer_verdict, no_grant::taken};

/// Step 1 of the tool form, before the hold, over the process table as it
/// reads now, and the place it holds for the child; one `[CAP-DENY]` line
/// for caps it refuses.
pub(crate) fn tool_step_one(
    caller: u32,
    requested: u64,
    root_len: u32,
    read_root: impl FnOnce() -> Result<Vec<u8>, i64>,
) -> Result<(First, Hold<'static>), i64> {
    let place = super::child_limits::check(caller);
    let held = crate::process::caps::bits(caller).unwrap_or(0);
    let run = crate::process::file_root(caller).flatten();
    let first = step_one(place.is_err(), requested, held, run.as_deref(), root_len, read_root)
        .inspect_err(|e| deny(*e, caller, requested))?;
    Ok((first, place.map_err(|_| EAGAIN)?))
}

/// The caller as the second step reads it, after the copies.
struct KernelLive<'h> {
    caller: u32,
    parent: Option<AttestedParent>,
    place: &'h Hold<'static>,
}

impl Live for KernelLive<'_> {
    type Auth = Authority;
    fn same_parent(&self) -> bool {
        self.parent.is_some_and(|p| p.pid() == self.caller)
    }
    fn start_rule(&self) -> bool {
        check(Form::Tool, Some(self.caller)).is_ok()
    }
    fn under_limit(&self) -> bool {
        super::child_limits::still(self.place)
    }
    fn run(&self) -> Option<Option<String>> {
        crate::process::file_root(self.caller)
    }
    fn authority(&self) -> Option<Authority> {
        developer().ok().map(|(_, authority)| authority)
    }
    fn held(&self) -> Option<u64> {
        crate::process::caps::bits(self.caller)
    }
    fn tree(&self) -> Option<&'static ToolTree> {
        crate::process::tool_tree(self.caller)
    }
}

/// Start the child step 1 admitted, in the place it holds, from `elf`, the one copy of the
/// image, named `image` on a named start, taking no console grant with `no_grant`. A refusal
/// of the second step is its errno; one of the start is the errno `errno` gives it.
pub(crate) fn spawn_tool_child(
    (elf, image, no_grant): (&[u8], Option<&str>, bool),
    caller: u32,
    first: &First,
    place: &Hold<'static>,
    args: &[u8],
    stdio: Routes,
    errno: fn(LoadError) -> i64,
) -> Result<u32, i64> {
    let live = KernelLive { caller, parent: AttestedParent::own_process(), place };
    let measured = crate::security::capsule_attest::MeasuredImage::of(elf);
    let grants = taken(no_grant, crate::security::dev_grants::granted(&measured));
    let second = step_two_why(&live, first, grants)
        .map_err(|why| tool_refused(why, caller, first.caps | grants))?;
    let parent = live.parent.ok_or(EPERM)?.placed(place.placed());
    let (tree, caps, root) = (second.tree, second.caps, &second.root);
    let verdict = developer_verdict(&measured, second.authority).ok_or(EPERM);
    let verdict = verdict.inspect_err(|e| deny(*e, caller, caps))?;
    let started = tool_line(tree, caller, &short(measured.digest()), caps, image, root);
    crate::sys::serial::println(started.as_bytes());
    let admitted = Cleared { image: &measured, verdict, caps: second.caps };
    start_at(parent, admitted, second.root, args, stdio).map_err(errno)
}

/// The line of an EPERM of step one or the verdict, naming the caller and caps.
fn deny(e: i64, caller: u32, caps: u64) {
    if e == EPERM {
        let line = alloc::format!("[CAP-DENY] tool spawn: pid={caller} caps={caps:#x} refused");
        crate::sys::serial::println(line.as_bytes());
    }
}
