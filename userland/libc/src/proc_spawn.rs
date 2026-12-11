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

/// `MkProcSpawn` request: the four files of a signed program, the capabilities
/// asked for the child, and its start blob, NUL-separated words the child
/// reads back with `MkArgs`. The child is always the caller, and its
/// capabilities must fit inside those of the caller. `reserved` holds the child
/// stdio routes (bits 0-1 stdout, 4-5 stdin); its other bits must be zero.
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

/// The child pid, or a negative errno: EPERM past the caller
/// capabilities, EBUSY with every declared endpoint pair live, EAGAIN at the
/// caller child limit, EACCES when a signature or the trailer refuses it.
pub extern "C" fn mk_proc_spawn(req: *const ProcSpawnRequest) -> i64 {
    // SAFETY: the pointers are those of the caller, passed on as given; this wrapper is
    // not yet unsafe (holes.md H-57). The kernel checks each against this
    // the mappings of the process: a wrong one fails or reaches only this process.
    unsafe { call_raw(N_MK_PROC_SPAWN, [req as u64, 0, 0, 0, 0, 0]) }
}

// The slice form (slice/spawn.rs) writes this layout through its own Request.
const _: () = {
    use core::mem::{offset_of, size_of};
    use crate::slice::spawn::Request as R;
    assert!(size_of::<ProcSpawnRequest>() == size_of::<R>());
    assert!(offset_of!(ProcSpawnRequest, elf_ptr) == offset_of!(R, ptrs));
    assert!(offset_of!(ProcSpawnRequest, trailer_ptr) == offset_of!(R, ptrs) + 24);
    assert!(offset_of!(ProcSpawnRequest, requested_caps) == offset_of!(R, requested_caps));
    assert!(offset_of!(ProcSpawnRequest, args_ptr) == offset_of!(R, args_ptr));
    assert!(offset_of!(ProcSpawnRequest, elf_len) == offset_of!(R, lens));
    assert!(offset_of!(ProcSpawnRequest, trailer_len) == offset_of!(R, lens) + 12);
    assert!(offset_of!(ProcSpawnRequest, args_len) == offset_of!(R, args_len));
    assert!(offset_of!(ProcSpawnRequest, reserved) == offset_of!(R, last));
};
