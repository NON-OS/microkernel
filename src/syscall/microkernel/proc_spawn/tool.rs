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

//! The arm of the tool form (ADR 0006, the route page).
//! `start_check::check`, in `run` of mod.rs, refuses the tool form first,
//! EPERM with one `[CAP-DENY] start` line, to every caller but a rooted
//! tool a caller started, holding LocalSign and ProcessSpawn. Such a caller
//! reaches `start`: on a development kernel EPERM for a tool of a tree
//! with a pack (named_only.rs, C2), then step 1 before the hold, the
//! hold, one copy of the arguments and of the image, then the child
//! (from_vfs/load/tool_child.rs); on a release kernel `refused`, EPERM. The
//! named form has its own arm (named.rs).

use super::super::errnos::{ERRNO_ACCES, ERRNO_AGAIN, ERRNO_INVAL, ERRNO_PERM};
use super::request::ProcSpawnRequest;
use crate::process::stdio_route::Routes;
use crate::security::local_build::{named_word, tool_admit as admit, tool_again};

// The answers of the two steps are the Linux errnos of this kernel.
const _: () = assert!(admit::EPERM == ERRNO_PERM && admit::EAGAIN == ERRNO_AGAIN);
const _: () = assert!(admit::EINVAL == ERRNO_INVAL && tool_again::EACCES == ERRNO_ACCES);
// The root step 1 copies before the hold is bounded by `UNHELD_MAX`: a form
// word that allows a longer root fails the build here.
const _: () = assert!(super::form::ROOT_MAX <= admit::UNHELD_MAX);
const _: () = assert!(named_word::ROOT_MAX <= admit::UNHELD_MAX);

/// Start the child of a well-formed tool form, on a development kernel:
/// EPERM to a tool of a pack tree, step 1 on the root, then the hold, then the copies,
/// then the second step and the start, each answering its errno.
#[cfg(feature = "nonos-dev-attest")]
pub(super) fn start(req: &ProcSpawnRequest, stdio: Routes) -> Result<i64, i64> {
    use super::super::capsule_load::{hold, read_blob, Artifact, Copied};
    use crate::kernel_core::process_spawn::capsule_spawn::{spawn_tool_child, tool_step_one};
    use crate::security::local_build::named_only::refuses_tool_form;
    let caller = crate::process::current_process_id().ok_or(ERRNO_PERM)?;
    // A tool of a tree with a pack starts by name alone (C2).
    if refuses_tool_form(crate::process::tool_tree(caller)) {
        let line = alloc::format!("[CAP-DENY] proc spawn: pid={caller} tool form, a pack tree");
        crate::sys::serial::println(line.as_bytes());
        return Err(ERRNO_PERM);
    }
    let (ptr, len) = (req.manifest_ptr, req.manifest_len);
    // A root fits one piece, so its copy never yields; step 1 makes its
    // strings of it, shelved below before the next yield.
    let read_root = || read_blob(Artifact::Manifest, ptr, len)?.take();
    let no_grant = req.reserved & super::form::NO_GRANT != 0;
    let asked = crate::security::local_build::no_grant::asked(no_grant, req.requested_caps);
    // The place held for the child is kept until the start returns.
    let (first, place) = tool_step_one(caller, asked, len, read_root)?;
    let run = Copied::keep(first.run.into_bytes())?;
    let root = Copied::keep(first.root.into_bytes())?;
    // The root is counted from here on, as the call keeps it.
    let _held = hold(&[
        (Artifact::Args, req.args_len),
        (Artifact::Manifest, req.manifest_len),
        (Artifact::Elf, req.elf_len),
    ])?;
    let args = read_blob(Artifact::Args, req.args_ptr, req.args_len)?;
    // The one copy of the image: measured and mapped from this buffer.
    let elf = read_blob(Artifact::Elf, req.elf_ptr, req.elf_len)?;
    // Off the shelf only now: the copy of the image was the last yield.
    let (args, elf) = (args.take()?, elf.take()?);
    let text = |c: Copied| alloc::string::String::from_utf8(c.take()?).map_err(|_| ERRNO_INVAL);
    let first = admit::First { caps: first.caps, run: text(run)?, root: text(root)? };
    let image = (&elf[..], None, no_grant);
    let pid = spawn_tool_child(image, caller, &first, &place, &args, stdio, super::errno::errno)?;
    Ok(i64::from(pid))
}

/// A release kernel admits no tool form: `refused`, EPERM.
#[cfg(not(feature = "nonos-dev-attest"))]
pub(super) fn start(_: &ProcSpawnRequest, _: Routes) -> Result<i64, i64> {
    Err(refused())
}

/// Refuse a well-formed tool form: EPERM, with the line naming the caller.
#[cfg(not(feature = "nonos-dev-attest"))]
pub(super) fn refused() -> i64 {
    let caller = crate::process::current_pid().unwrap_or(0);
    let line = alloc::format!("[CAP-DENY] proc spawn: pid={caller} tool form, not admitted yet");
    crate::sys::serial::println(line.as_bytes());
    ERRNO_PERM
}
