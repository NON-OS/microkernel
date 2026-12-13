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

//! `MkProcSpawn(req_ptr)`: start a signed program as the child of the caller.
//!
//! The caller holds `ProcessSpawn` and hands the kernel the program four
//! signed files, the capabilities it asks for the child, and the start blob
//! the child reads back as its argument vector. The kernel verifies those
//! exact bytes as any capsule load does, bounds the child strictly inside the
//! caller, and returns the pid of the child. The caller then feeds its stdin with
//! `MkProcInput`, drains its output with `MkProcOutput` and collects its
//! status with `MkWait`, all of which already answer only the parent.

mod copy;
mod errno;
mod form;
mod local;
mod request;
mod start_form;
mod tool;

use super::capsule_load::{hold, read_blob, Artifact};
use super::errnos::{ERRNO_FAULT, ERRNO_INVAL, ERRNO_PERM};
use crate::kernel_core::process_spawn::capsule_spawn::{spawn_child, CapsuleArtifacts};
use crate::security::local_build::start_check::check;
use copy::copy;
use errno::errno;
use form::{tool_form, TOOL_FORM};
use local::local;
use request::{ProcSpawnRequest, RELEASE_FORM};
use start_form::start_form;

pub fn sys_proc_spawn(req_ptr: u64) -> i64 {
    match run(req_ptr) {
        Ok(pid) => pid,
        Err(errno) => errno,
    }
}

fn run(req_ptr: u64) -> Result<i64, i64> {
    let size = core::mem::size_of::<ProcSpawnRequest>();
    if crate::usercopy::validate_user_read(req_ptr, size).is_err() {
        return Err(ERRNO_FAULT);
    }
    let req: ProcSpawnRequest =
        crate::usercopy::read_user_value(req_ptr).map_err(|_| ERRNO_FAULT)?;
    // The reserved word says where the stdout of the child goes and its stdin
    // comes from (process::stdio_route); every other bit must still be zero.
    let release = req.reserved & RELEASE_FORM != 0;
    let Some(stdio) = crate::process::stdio_route::Routes::from_request(
        req.reserved & !(RELEASE_FORM | TOOL_FORM),
    ) else {
        return Err(ERRNO_INVAL);
    };
    // A release form carries no certificate: a request naming both is no
    // form at all.
    if release && req.cert_len != 0 {
        return Err(ERRNO_INVAL);
    }
    // The tool form (form.rs): beside another form, with no manifest or one
    // past a root, or with no image, it is no form. Then the start rule, on
    // the process of the caller, for the form the request names, which
    // refuses the tool form first; the arm of tool.rs waits for unit 8. All
    // before the hold, so nothing is reserved, copied or started.
    let (cert, manifest, trailer) = (req.cert_len, req.manifest_len, req.trailer_len);
    let tool = tool_form(req.reserved, release, cert, manifest, trailer, req.elf_len);
    let Some(tool) = tool else { return Err(ERRNO_INVAL) };
    let form = start_form(tool, release, cert, manifest, trailer);
    check(form, crate::process::current_process_id()).map_err(|_| ERRNO_PERM)?;
    if tool {
        return Err(tool::refused());
    }
    // Held until the spawn returns, on either form, with the image copied
    // last.
    let _held = hold(&[
        (Artifact::Args, req.args_len),
        (Artifact::Cert, req.cert_len),
        (Artifact::Manifest, req.manifest_len),
        (Artifact::Trailer, req.trailer_len),
        (Artifact::Elf, req.elf_len),
    ])?;
    let args = read_blob(Artifact::Args, req.args_ptr, req.args_len)?;
    if req.cert_len == 0 {
        if release {
            return local::release(&req, &args, stdio);
        }
        if req.manifest_len == 0 && req.trailer_len == 0 {
            return copy(&req, &args, stdio);
        }
        return local(&req, &args, stdio);
    }
    let cert = read_blob(Artifact::Cert, req.cert_ptr, req.cert_len)?;
    let manifest = read_blob(Artifact::Manifest, req.manifest_ptr, req.manifest_len)?;
    let trailer = read_blob(Artifact::Trailer, req.trailer_ptr, req.trailer_len)?;
    let elf = read_blob(Artifact::Elf, req.elf_ptr, req.elf_len)?;
    let artifacts = CapsuleArtifacts { elf, cert, manifest, trailer };
    let pid = spawn_child(artifacts, req.requested_caps, &args, stdio).map_err(errno)?;
    Ok(pid as i64)
}
