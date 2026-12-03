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

//! `MkProcSpawn`'s local form (request.rs): a program this machine built,
//! proved by its tag and held to the file root the manifest field names.

use super::super::capsule_load::{read_blob, Artifact};
use super::super::errnos::ERRNO_INVAL;
use super::errno::errno;
use super::request::ProcSpawnRequest;
use crate::kernel_core::process_spawn::capsule_spawn::spawn_local_child;
use crate::process::stdio_route::Routes;

/// The longest file root a local-form request may name.
const FILE_ROOT_MAX: usize = 4096;

pub(super) fn local(req: &ProcSpawnRequest, args: &[u8], stdio: Routes) -> Result<i64, i64> {
    if req.manifest_len == 0 || req.manifest_len as usize > FILE_ROOT_MAX {
        return Err(ERRNO_INVAL);
    }
    let root = read_blob(Artifact::Manifest, req.manifest_ptr, req.manifest_len)?;
    let root = core::str::from_utf8(&root).map_err(|_| ERRNO_INVAL)?;
    let elf = read_blob(Artifact::Elf, req.elf_ptr, req.elf_len)?;
    let trailer = read_blob(Artifact::Trailer, req.trailer_ptr, req.trailer_len)?;
    let pid =
        spawn_local_child(&elf, &trailer, req.requested_caps, root, args, stdio).map_err(errno)?;
    Ok(pid as i64)
}
