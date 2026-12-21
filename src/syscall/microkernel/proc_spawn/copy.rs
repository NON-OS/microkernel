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

//! `MkProcSpawn` copy form (request.rs): the program of the caller again,
//! from its ELF alone, admitted by what the spawn gate proved this boot
//! (capsule_spawn::admitted_copies).

use super::super::capsule_load::{read_blob, Artifact, Copied};
use super::super::errnos::ERRNO_INVAL;
use super::errno::errno;
use super::request::ProcSpawnRequest;
use crate::kernel_core::process_spawn::capsule_spawn::spawn_copy_child;
use crate::process::stdio_route::Routes;

pub(super) fn copy(req: &ProcSpawnRequest, args: Copied, stdio: Routes) -> Result<i64, i64> {
    // The caps of a copy are the admission of its program inside those of the caller: none
    // are asked for, so the word stays free for a later meaning.
    if req.requested_caps != 0 {
        return Err(ERRNO_INVAL);
    }
    let elf = read_blob(Artifact::Elf, req.elf_ptr, req.elf_len)?;
    // Off the shelf only now: the copy of the image was the last yield.
    let (elf, args) = (elf.take()?, args.take()?);
    let pid = spawn_copy_child(&elf, &args, stdio).map_err(errno)?;
    Ok(i64::from(pid))
}
