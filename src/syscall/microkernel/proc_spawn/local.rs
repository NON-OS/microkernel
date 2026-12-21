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

//! `MkProcSpawn` local form (request.rs): a program this machine built,
//! proved by its tag and held to the file root the manifest field names;
//! and its release form, read the same way and proved by a release root.

use super::super::capsule_load::{read_blob, Artifact, Copied};
use super::super::errnos::ERRNO_INVAL;
use super::errno::errno;
use super::form::ROOT_MAX;
use super::request::ProcSpawnRequest;
use crate::kernel_core::process_spawn::capsule_spawn::{
    spawn_local_child, spawn_release_child, LoadError,
};
use crate::process::stdio_route::Routes;

pub(super) fn local(req: &ProcSpawnRequest, args: Copied, stdio: Routes) -> Result<i64, i64> {
    cert_less(req, args, stdio, spawn_local_child)
}

/// The release form (request.rs): a program built on another machine,
/// proved by a release root the person enrolled, held to the same file root.
pub(super) fn release(req: &ProcSpawnRequest, args: Copied, stdio: Routes) -> Result<i64, i64> {
    cert_less(req, args, stdio, spawn_release_child)
}

type Spawn = fn(&[u8], &[u8], u64, &str, &[u8], Routes) -> Result<u32, LoadError>;

fn cert_less(
    req: &ProcSpawnRequest,
    args: Copied,
    stdio: Routes,
    spawn: Spawn,
) -> Result<i64, i64> {
    if req.manifest_len == 0 || req.manifest_len > ROOT_MAX {
        return Err(ERRNO_INVAL);
    }
    let root = read_blob(Artifact::Manifest, req.manifest_ptr, req.manifest_len)?;
    if !root.holds(|r| core::str::from_utf8(r).is_ok())? {
        return Err(ERRNO_INVAL);
    }
    let trailer = read_blob(Artifact::Trailer, req.trailer_ptr, req.trailer_len)?;
    let elf = read_blob(Artifact::Elf, req.elf_ptr, req.elf_len)?;
    // Off the shelf only now: the copy of the image was the last yield.
    let (root, trailer, elf, args) = (root.take()?, trailer.take()?, elf.take()?, args.take()?);
    let root = core::str::from_utf8(&root).map_err(|_| ERRNO_INVAL)?;
    let pid = spawn(&elf, &trailer, req.requested_caps, root, &args, stdio).map_err(errno)?;
    Ok(i64::from(pid))
}
