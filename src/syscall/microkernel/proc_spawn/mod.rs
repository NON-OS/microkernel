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

//! `MkProcSpawn(req_ptr)`: start a signed program as the caller's own child.
//!
//! The caller holds `ProcessSpawn` and hands the kernel the program's four
//! signed files, the capabilities it asks for the child, and the start blob
//! the child reads back as its argument vector. The kernel verifies those
//! exact bytes as any capsule load does, bounds the child strictly inside the
//! caller, and returns the child's pid. The caller then feeds its stdin with
//! `MkProcInput`, drains its output with `MkProcOutput` and collects its
//! status with `MkWait`, all of which already answer only the parent.

mod request;

use super::capsule_load::{read_blob, Artifact};
use super::errnos::{ERRNO_ACCES, ERRNO_AGAIN, ERRNO_BUSY, ERRNO_FAULT, ERRNO_INVAL, ERRNO_PERM, ERRNO_SRCH};
use crate::kernel_core::process_spawn::capsule_spawn::{spawn_child, CapsuleArtifacts, LoadError, SpawnError};
use request::ProcSpawnRequest;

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
    // The reserved word says where the child's stdout goes and its stdin
    // comes from (process::stdio_route); every other bit must still be zero.
    let Some(stdio) = crate::process::stdio_route::Routes::from_request(req.reserved) else {
        return Err(ERRNO_INVAL);
    };
    let args = read_blob(Artifact::Args, req.args_ptr, req.args_len)?;
    let artifacts = CapsuleArtifacts {
        elf: read_blob(Artifact::Elf, req.elf_ptr, req.elf_len)?,
        cert: read_blob(Artifact::Cert, req.cert_ptr, req.cert_len)?,
        manifest: read_blob(Artifact::Manifest, req.manifest_ptr, req.manifest_len)?,
        trailer: read_blob(Artifact::Trailer, req.trailer_ptr, req.trailer_len)?,
    };
    let pid = spawn_child(artifacts, req.requested_caps, &args, stdio).map_err(errno)?;
    Ok(pid as i64)
}

fn errno(e: LoadError) -> i64 {
    match e {
        LoadError::Manifest | LoadError::EmptyImage => ERRNO_INVAL,
        LoadError::ReservedName | LoadError::BeyondParent => ERRNO_PERM,
        LoadError::Busy => ERRNO_BUSY,
        LoadError::Limit => ERRNO_AGAIN,
        // Killed while it was being installed: no such process is left.
        LoadError::Spawn(SpawnError::Killed) => ERRNO_SRCH,
        LoadError::TrustAnchor | LoadError::Spawn(_) => ERRNO_ACCES,
    }
}
