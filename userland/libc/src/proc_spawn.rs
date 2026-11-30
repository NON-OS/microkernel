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

use crate::syscall::{call_raw, N_MK_PROC_SPAWN};

/// `MkProcSpawn`'s request: a signed program's four files, the capabilities
/// asked for the child, and its start blob, NUL-separated words the child
/// reads back with `MkArgs`. The child is always the caller's own, and its
/// capabilities must fit inside the caller's. `reserved` must be zero.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcSpawnRequest {
    pub elf_ptr: u64,
    pub cert_ptr: u64,
    pub manifest_ptr: u64,
    pub trailer_ptr: u64,
    pub requested_caps: u64,
    pub args_ptr: u64,
    pub elf_len: u32,
    pub cert_len: u32,
    pub manifest_len: u32,
    pub trailer_len: u32,
    pub args_len: u32,
    pub reserved: u32,
}

/// The child's pid, or a negative errno: EPERM past the caller's
/// capabilities, EBUSY with every declared endpoint pair live, EAGAIN at the
/// caller's child limit, EACCES when a signature or the trailer refuses it.
pub extern "C" fn mk_proc_spawn(req: *const ProcSpawnRequest) -> i64 {
    call_raw(N_MK_PROC_SPAWN, [req as u64, 0, 0, 0, 0, 0])
}
