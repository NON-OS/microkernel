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

//! The arm of the named form (ADR 0006, decision 4 of the go page, C1 of
//! the go run page): a tool child started from an image the kernel
//! carries, asked by its name with no image bytes. The rule answers first
//! (security/local_build/named_rule.rs): the start rule, EPERM; the form
//! word, EINVAL; and only then are the name and the root read, each
//! bounded by the word, the root held below the child tree, EINVAL, and
//! the name looked up in the pack of the tree of the caller, ENOENT. Then
//! step 1 of the tool form, the hold of the arguments alone, and the child
//! from the bytes of the pack (from_vfs/load/tool_child.rs), never a copy
//! from user memory. On a release kernel the route is not granted and
//! `refused` answers EPERM before anything is read.

use super::super::errnos::{ERRNO_INVAL, ERRNO_NOENT, ERRNO_PERM};
use super::form::NamedForm;
use super::request::ProcSpawnRequest;
use crate::security::local_build::named_rule::Refusal;
#[cfg(feature = "nonos-dev-attest")]
use crate::security::local_build::named_word::Word;
use crate::security::local_build::named_word::{NAME_MAX, ROOT_MAX};
use crate::security::local_build::tool_admit::UNHELD_MAX;

// The refusals of the rule are the Linux errnos of this kernel.
const _: () = assert!(Refusal::Perm as i64 == ERRNO_PERM && Refusal::NoEnt as i64 == ERRNO_NOENT);
const _: () = assert!(Refusal::Inval as i64 == ERRNO_INVAL);
// The name and the root the arm copies before the hold, bounded together.
const _: () = assert!(ROOT_MAX + NAME_MAX <= UNHELD_MAX);

/// The fields of the request the form word is read from.
#[cfg(feature = "nonos-dev-attest")]
fn word(req: &ProcSpawnRequest) -> Word {
    let (reserved, cert_len, elf_len) = (req.reserved, req.cert_len, req.elf_len);
    Word {
        reserved,
        cert_len,
        manifest_len: req.manifest_len,
        trailer_len: req.trailer_len,
        elf_len,
    }
}

/// Start the child a named form asks, on a development kernel.
#[cfg(feature = "nonos-dev-attest")]
pub(super) fn start(req: &ProcSpawnRequest, _: NamedForm) -> Result<i64, i64> {
    use super::super::capsule_load::{hold, read_blob, Artifact};
    use crate::kernel_core::process_spawn::capsule_spawn::{spawn_tool_child, tool_step_one};
    use crate::process::stdio_route::Routes;
    use crate::security::local_build::named_pack::PACKS;
    use crate::security::local_build::named_rule::{gate, named, Asked, Caller, ROUTE};
    use crate::security::local_build::named_word::NAMED_FORM;
    let pid = crate::process::current_process_id().ok_or(ERRNO_PERM)?;
    let run = crate::process::file_root(pid).flatten();
    let caller = Caller {
        rooted: crate::process::rooted(pid),
        tool: crate::process::tool(pid),
        started_by: crate::process::started_by(pid),
        caps: crate::process::caps::bits(pid).unwrap_or(0),
        tree: crate::process::tool_tree(pid),
        root: run.as_deref(),
    };
    let w = word(req);
    // EPERM, then EINVAL, before any byte the request names is read.
    gate(ROUTE, &caller, w).map_err(|r| refusal(r, pid))?;
    let name = read_blob(Artifact::Elf, req.elf_ptr, req.elf_len)?;
    let root = read_blob(Artifact::Manifest, req.manifest_ptr, req.manifest_len)?;
    // Off the shelf now: a name, a root and the args below each fit one
    // piece, so no copy of this arm yields.
    let (name, root) = (name.take()?, root.take()?);
    let asked = Asked { root: &root, name: &name };
    let image = named(&caller, w, asked, PACKS).map_err(|r| refusal(r, pid))?.image;
    let stdio = Routes::from_request(req.reserved & !NAMED_FORM).ok_or(ERRNO_INVAL)?;
    // The place held for the child is kept until the start returns.
    let (first, place) = tool_step_one(pid, req.requested_caps, req.manifest_len, || Ok(root))?;
    // The root and the name are counted from here on, as the call keeps them.
    let _held = hold(&[
        (Artifact::Args, req.args_len),
        (Artifact::Manifest, req.manifest_len),
        (Artifact::Elf, req.elf_len),
    ])?;
    // The image was taken from the tree read at the gate; a tree read since
    // that is not the same one is EPERM.
    if !caller.tree.zip(crate::process::tool_tree(pid)).is_some_and(|(a, b)| core::ptr::eq(a, b)) {
        return Err(refusal(Refusal::Perm, pid));
    }
    let args = read_blob(Artifact::Args, req.args_ptr, req.args_len)?.take()?;
    let errno = super::errno::errno;
    // A named form never takes the word of bit 11 (named_word.rs).
    let bytes = (image.bytes, Some(image.name), false);
    let child = spawn_tool_child(bytes, pid, &first, &place, &args, stdio, errno)?;
    Ok(i64::from(child))
}

/// The named form on a release kernel: EPERM before anything is read.
#[cfg(not(feature = "nonos-dev-attest"))]
pub(super) fn start(_: &ProcSpawnRequest, _: NamedForm) -> Result<i64, i64> {
    Err(refusal(Refusal::Perm, crate::process::current_pid().unwrap_or(0)))
}

/// The errno of a refusal of the rule, with one `[CAP-DENY]` line for EPERM.
fn refusal(r: Refusal, pid: u32) -> i64 {
    if r == Refusal::Perm {
        let line = alloc::format!("[CAP-DENY] proc spawn: pid={pid} named form refused");
        crate::sys::serial::println(line.as_bytes());
    }
    r as i64
}
