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

//! The raw requests the refusal checks make: MkLocalSign's tag and
//! MkProcSpawn's local form, as std's Command would make them.

use super::{tag4, MLSG};
use crate::raw::{self, call1, call4};

fn call6(nr: u64, a: [u64; 5]) -> i64 {
    let ret: i64;
    // SAFETY: the NONOS syscall ABI: number in rax, arguments in rdi, rsi,
    // rdx, r10 and r8; the instruction clobbers rcx and r11.
    unsafe {
        core::arch::asm!("syscall", inlateout("rax") nr as i64 => ret, in("rdi") a[0], in("rsi") a[1],
            in("rdx") a[2], in("r10") a[3], in("r8") a[4], lateout("rcx") _, lateout("r11") _,
            options(nostack));
    }
    ret
}

/// This machine's tag over `elf` holding `caps`, or MkLocalSign's errno.
pub(super) fn tag(elf: &[u8], caps: u64) -> Result<Vec<u8>, i64> {
    let len = call6(MLSG, [elf.as_ptr() as u64, elf.len() as u64, caps, 0, 0]);
    if len <= 0 {
        return Err(len);
    }
    let mut out = vec![0u8; len as usize];
    let rc = call6(
        MLSG,
        [elf.as_ptr() as u64, elf.len() as u64, caps, out.as_mut_ptr() as u64, len as u64],
    );
    if rc < 0 {
        return Err(rc);
    }
    Ok(out)
}

/// MkProcSpawn's local form: no certificate, the root in the manifest field.
pub(super) fn spawn_local(elf: &[u8], trailer: &[u8], caps: u64, root: &[u8]) -> i64 {
    let args = b"build-script\0local";
    let req = raw::SpawnRequest {
        elf_ptr: elf.as_ptr() as u64,
        cert_ptr: 0,
        manifest_ptr: root.as_ptr() as u64,
        trailer_ptr: trailer.as_ptr() as u64,
        requested_caps: caps,
        args_ptr: args.as_ptr() as u64,
        elf_len: elf.len() as u32,
        cert_len: 0,
        manifest_len: root.len() as u32,
        trailer_len: trailer.len() as u32,
        args_len: args.len() as u32,
        reserved: 3,
    };
    call1(raw::MSPN, &req as *const raw::SpawnRequest as u64)
}

/// Reap a child the refusal checks started by mistake, so a FAIL does not
/// leave it running.
pub(super) fn reap(pid: i64) {
    if pid > 0 {
        call4(MKIL, pid as u64, SIGKILL, 0, 0);
        call4(raw::MWAT, pid as u64, 5_000, 0, 0);
    }
}

const MKIL: u64 = tag4(b"MKIL");
const SIGKILL: u64 = 9;
